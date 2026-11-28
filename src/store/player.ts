import { clamp, pick, range, shuffle } from 'es-toolkit'
import { create, StateCreator } from 'zustand'
import { persist } from 'zustand/middleware'

import { PlaylistSnapshot } from '@/tauri/playlist'
import { Song } from '@/tauri/song'

export interface PlayerStore {
  playMode: PlayMode
  volume: number

  /**
   * 当前歌曲在 `playOrder` 中的位置
   */
  currentIndex: number
  /**
   * 「下一首播放」队列。后添加的先播，且不随播放模式变化
   */
  nextQueue: Song[]
  playlist: Song[]
  /**
   * 当前播放顺序，元素是 `playlist` 的 index。动态维护内容，实现随机播放
   */
  playOrder: number[]
  /**
   * 播放请求计数。递增表示需要开始播放：选择新的播放列表，或者切换到别的歌曲
   *
   * @default 0
   */
  playSignal: number

  setVolume: (volume: number) => void

  /**
   * 从播放队列中移除单首歌曲
   */
  removeFromPlaylist: (id: number) => void
  /**
   * 启动时恢复上次的播放队列。不会触发播放
   */
  restorePlaylist: (snapshot: PlaylistSnapshot) => void
  setPlaylist: (playlist: Song[]) => void
  setPlayMode: (mode: PlayMode) => void

  /**
   * 添加到「下一首播放」。当前没有播放队列时会直接开始播放
   */
  addNext: (song: Song) => void

  next: () => void
  prev: () => void
  setCurrentIndex: (index: number) => void
  setCurrentSong: (id: number) => void
}

export type PlayMode = 'random' | 'sequence' | 'single'

function middleware(fn: StateCreator<PlayerStore>) {
  return persist(fn, {
    name: 'music',
    version: 1,
    partialize: state => pick(state, ['playMode', 'volume'])
  })
}

export const usePlayerStore = create<PlayerStore>()(
  middleware((set, get) => ({
    playMode: 'sequence',
    volume: 1,

    currentIndex: 0,
    nextQueue: [],
    playlist: [],
    playOrder: [],
    playSignal: 0,

    setVolume: volume => set({ volume: clamp(volume, 0, 1) }),

    removeFromPlaylist: id => {
      const { currentIndex, nextQueue, playlist, playOrder } = get()

      const playlistIndex = playlist.findIndex(song => song.id === id)
      if (playlistIndex === -1) return

      const nextPlaylist = playlist.filter((_, index) => index !== playlistIndex)

      // playOrder 存的是 playlist 下标，删掉一项后后面的下标要整体前移
      const nextPlayOrder = playOrder.filter(index => index !== playlistIndex).map(index => (index > playlistIndex ? index - 1 : index))

      // 播放歌曲索引更新
      let nextCurrentIndex = currentIndex
      const orderPosition = playOrder.indexOf(playlistIndex)
      if (orderPosition !== -1) {
        if (orderPosition < currentIndex) {
          // 删的是当前歌曲之前的：位置前移一位
          nextCurrentIndex = currentIndex - 1
        } else if (orderPosition === currentIndex) {
          // 删的正是当前歌曲：位置不变，接着播队列里的下一首
          nextCurrentIndex = Math.min(currentIndex, nextPlayOrder.length - 1)
        }
      }

      set({
        currentIndex: clamp(nextCurrentIndex, 0, Math.max(nextPlayOrder.length - 1, 0)),
        // 手动移除的歌曲不该再被「下一首播放」插回来
        nextQueue: nextQueue.filter(song => song.id !== id),
        playlist: nextPlaylist,
        playOrder: nextPlayOrder
      })
    },
    restorePlaylist: ({ current_song_id, songs }) => {
      const { playMode } = get()

      const playlistIndex = songs.findIndex(song => song.id === current_song_id)
      const indexOrder = range(songs.length)

      // 随机模式下把当前歌曲排在队首，和 setPlayMode 的行为保持一致
      const playOrder =
        playMode === 'random' && playlistIndex !== -1 ? [playlistIndex, ...shuffle(indexOrder.filter(index => index !== playlistIndex))] : indexOrder

      set({
        currentIndex: Math.max(playOrder.indexOf(playlistIndex), 0),
        playlist: songs,
        playOrder
      })
    },
    setPlaylist: playlist => {
      const { playMode, playSignal } = get()

      const indexOrder = range(playlist.length)

      set({
        currentIndex: 0,
        // 换成新的播放队列，之前的「下一首播放」作废
        nextQueue: [],
        playlist,
        playOrder: playMode === 'random' ? shuffle(indexOrder) : indexOrder,
        playSignal: playSignal + 1
      })
    },
    setPlayMode: playMode => {
      const { currentIndex, playOrder } = get()
      const count = playOrder.length

      if (count === 0) {
        set({ currentIndex: 0, playMode, playOrder: [] })
        return
      }

      const currentSongIndex = playOrder[currentIndex]

      if (playMode === 'random') {
        const remaining = range(count).filter(index => index !== currentSongIndex)
        set({
          currentIndex: 0,
          playMode,
          playOrder: [currentSongIndex, ...shuffle(remaining)]
        })
        return
      }

      if (playMode === 'sequence') {
        const newPlayOrder = range(count)
        set({
          currentIndex: newPlayOrder.indexOf(currentSongIndex),
          playMode,
          playOrder: newPlayOrder
        })
        return
      }

      set({ playMode })
    },

    addNext: song => {
      const { nextQueue, playOrder, setPlaylist } = get()

      // 没有播放队列时不存在「下一首」，直接开始播放
      if (playOrder.length === 0) {
        setPlaylist([song])
        return
      }

      // 后添加的排在最前，next 时先取到
      set({ nextQueue: [song, ...nextQueue] })
    },

    next: () => {
      const { currentIndex, nextQueue, playlist, playOrder, playSignal } = get()
      const count = playOrder.length

      if (count === 0) return

      // 「下一首播放」优先，不参与随机打乱和循环
      const queued = nextQueue[0]

      if (queued) {
        const currentSongIndex = playOrder[currentIndex]
        let nextPlaylist = playlist
        let queuedIndex = playlist.findIndex(song => song.id === queued.id)

        // 不在队列里，或者就是正在播放的这一项：追加一份，免得挪动当前播放位置
        if (queuedIndex === -1 || queuedIndex === currentSongIndex) {
          nextPlaylist = [...playlist, queued]
          queuedIndex = nextPlaylist.length - 1
        }

        // 已在队列中的先摘掉，再插到当前歌曲之后
        const remainingOrder = playOrder.filter(index => index !== queuedIndex)
        const insertIndex = remainingOrder.indexOf(currentSongIndex) + 1

        set({
          currentIndex: insertIndex,
          nextQueue: nextQueue.slice(1),
          playlist: nextPlaylist,
          playOrder: [...remainingOrder.slice(0, insertIndex), queuedIndex, ...remainingOrder.slice(insertIndex)],
          playSignal: playSignal + 1
        })

        return
      }

      // 单曲循环不影响手动下一首
      if (currentIndex < count - 1) {
        set({
          currentIndex: currentIndex + 1,
          playSignal: playSignal + 1
        })
        return
      }

      // 播放到队列末尾，重新打乱歌曲顺序
      // if (playMode === 'random') {
      //   const currentSongIndex = playOrder[currentIndex]
      //   const remaining = range(count).filter(index => index !== currentSongIndex)
      //   set({
      //     // 当前歌曲留在队首当「上一首」，从新队列的第一首接着播，避免又停在当前这首上
      //     currentIndex: Math.min(1, count - 1),
      //     playOrder: [currentSongIndex, ...shuffle(remaining)],
      //     playSignal: playSignal + 1
      //   })
      //   return
      // }

      set({
        currentIndex: 0,
        playSignal: playSignal + 1
      })
    },
    prev: () => {
      const { currentIndex, playOrder, playSignal } = get()
      const count = playOrder.length

      if (count === 0) return

      set({
        currentIndex: currentIndex > 0 ? currentIndex - 1 : count - 1,
        playSignal: playSignal + 1
      })
    },
    setCurrentIndex: index => {
      const { playOrder, playSignal } = get()
      const count = playOrder.length

      set({
        currentIndex: count > 0 ? clamp(index, 0, count - 1) : 0,
        playSignal: playSignal + 1
      })
    },
    setCurrentSong: id => {
      const { playlist, playOrder, playSignal } = get()

      const playlistIndex = playlist.findIndex(song => song.id === id)
      if (playlistIndex === -1) return

      const currentIndex = playOrder.indexOf(playlistIndex)
      if (currentIndex === -1) return

      set({
        currentIndex,
        playSignal: playSignal + 1
      })
    }
  }))
)
