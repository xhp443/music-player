import { invoke } from '@tauri-apps/api/core'

import { Page } from './page'

export interface ListSongsParams {
  /**
   * 按标题、艺术家或专辑模糊搜索
   */
  keyword?: string
  /**
   * 页码，从 1 开始
   */
  page?: number
  pageSize?: number
}

export interface Song {
  album: null | string
  artist: string[]
  bit_depth: null | number
  bitrate: null | number
  channels: null | number
  cover_path: null | string
  created_at: string
  duration_ms: null | number
  file_modified_at: number
  file_size: number
  folder_id: null | number
  id: number
  lyrics_path: null | string
  path: string
  quality: null | SongQuality
  sample_rate: null | number
  title: string
  track_number: null | number
  updated_at: string
}

/**
 * 音质等级：HQ 有损 / SQ CD 级无损 / HR 高解析
 */
export type SongQuality = 'HQ' | 'HR' | 'SQ'

/**
 * 标签修改补丁。
 *
 * 不传的字段保持不变，传 `null` 表示删除该标签，传值表示覆盖。
 * 字符串传空串等同于删除。
 */
export interface SongTagPatch {
  album?: null | string
  album_artist?: null | string
  /**
   * 多值标签，写入时合并成一个逗号分隔的字符串
   */
  artist?: null | string[]
  comment?: null | string
  disk_number?: null | number
  disk_total?: null | number
  genre?: null | string
  lyrics?: null | string
  title?: null | string
  track_number?: null | number
  track_total?: null | number
  year?: null | string
}

/**
 * 音频文件里的可编辑标签
 */
export interface SongTags {
  album: null | string
  album_artist: null | string
  /**
   * 多值标签，拆分后的艺术家列表
   */
  artist: string[]
  comment: null | string
  disk_number: null | number
  disk_total: null | number
  genre: null | string
  lyrics: null | string
  title: null | string
  track_number: null | number
  track_total: null | number
  /**
   * 年份或完整日期，例如 2024、2024-06-03
   */
  year: null | string
}

/**
 * 读取音频文件里的标签，用于元数据编辑表单回填
 */
export function getSongTags(songId: number) {
  return invoke<SongTags>('get_song_tags', { songId })
}

/**
 * 查询全部歌曲（不分页），用于「播放全部」这类需要完整列表的场景
 */
export function listAllSongs({ keyword }: Pick<ListSongsParams, 'keyword'> = {}) {
  return invoke<Song[]>('list_all_songs', {
    keyword: keyword ?? null
  })
}

/**
 * 分页查询歌曲
 */
export function listSongs({ keyword, page, pageSize }: ListSongsParams = {}) {
  return invoke<Page<Song>>('list_songs', {
    keyword: keyword ?? null,
    page: page ?? null,
    pageSize: pageSize ?? null
  })
}

/**
 * 修改音频文件里的标签。
 *
 * 直接写回源文件，成功后同步数据库并返回更新后的歌曲。
 */
export function updateSongTags(songId: number, tags: SongTagPatch) {
  return invoke<Song>('update_song_tags', { songId, tags })
}
