'use client'

import Image from 'next/image'
import Link from 'next/link'
import React from 'react'

import { createColumnHelper } from '@tanstack/react-table'
import { convertFileSrc } from '@tauri-apps/api/core'
import { cn } from 'cn'

import { DataTable, dataTableFeatures } from '@/components/data-table'
import { formatDuration } from '@/lib/format'
import { Song } from '@/tauri/song'

import { CellBodyIndex, CellBodyIndexDialog } from './cell-body-index'
import { CellHeaderIndex } from './cell-header-index'
import { QualityBadge } from './quality-badge'

interface SongTableContextValue {
  /**
   * 刷新表格数据
   */
  onRefresh: () => void
  /**
   * 播放全部。分页时已加载的行并非完整列表，需要完整列表时由调用方注入；不传则播放已加载的行
   */
  playAll?: () => Promise<void>
}

export const SongTableContext = React.createContext<SongTableContextValue>(null!)

const columnHelper = createColumnHelper<typeof dataTableFeatures, Song>()
const titleCollator = new Intl.Collator('zh-CN', { numeric: true, sensitivity: 'base' })

const columns = columnHelper.columns([
  columnHelper.display({
    cell: CellBodyIndex,
    header: CellHeaderIndex,
    id: 'index',
    meta: {
      className: cn('w-12')
    }
  }),
  columnHelper.accessor('title', {
    header: '标题',
    meta: {
      enableSorting: true
    },
    sortFn: (rowA, rowB, columnId) => titleCollator.compare(rowA.getValue(columnId), rowB.getValue(columnId)),
    cell: ({ cell }) => {
      const song = cell.row.original
      return (
        <div className="flex items-center gap-2">
          {song.cover_path ? (
            <Image alt={song.title} className="shrink-0 rounded-sm" height={40} src={convertFileSrc(song.cover_path)} width={40} />
          ) : (
            <div className="size-10 shrink-0 rounded-sm bg-muted" />
          )}
          <div className="grid">
            <p className="truncate">{song.title}</p>
            <div className="flex items-center gap-1 overflow-hidden">
              <QualityBadge quality={song.quality} />
              <p className="truncate text-muted-foreground">
                {song.artist.map((artist, index) => (
                  <React.Fragment key={artist}>
                    {index > 0 && <span>, </span>}
                    <Link className="link" href={`/artist/details?name=${encodeURIComponent(artist)}`}>
                      {artist}
                    </Link>
                  </React.Fragment>
                ))}
              </p>
            </div>
          </div>
        </div>
      )
    }
  }),
  columnHelper.accessor('album', {
    header: '专辑',
    meta: {
      className: cn('truncate'),
      enableSorting: true
    },
    cell: ({ cell }) => {
      const album = cell.getValue()
      if (!album) return null
      return (
        <Link className="link" href={`/album/details?name=${encodeURIComponent(album)}`}>
          {album}
        </Link>
      )
    }
  }),
  columnHelper.accessor('duration_ms', {
    header: '时长',
    sortFn: 'datetime',
    meta: {
      className: cn('w-30 tabular-nums'),
      enableSorting: true
    },
    cell: ({ cell }) => {
      const duration = cell.getValue<number>()
      if (!duration) return null
      return formatDuration(duration)
    }
  })
])

interface SongTableProps {
  /**
   * 是否还有未加载的数据
   */
  hasMore?: boolean
  songs: Song[]
  /**
   * 滚动到底部附近时触发加载下一页；不传则只渲染已有数据
   */
  loadMoreRows?: () => Promise<void>
  /**
   * 刷新时触发
   */
  onRefresh: () => void
  /**
   * 播放全部。分页数据只包含已加载的行，需要完整列表时由调用方自行获取；不传则直接播放已加载的行
   */
  playAll?: () => Promise<void>
}

export function SongTable({ hasMore, loadMoreRows, playAll, songs, onRefresh }: SongTableProps) {
  const contextValue = React.useMemo<SongTableContextValue>(() => ({ playAll, onRefresh }), [onRefresh, playAll])

  return (
    <SongTableContext value={contextValue}>
      <DataTable columns={columns} data={songs} hasMore={hasMore} loadMoreRows={loadMoreRows} />

      <CellBodyIndexDialog />
    </SongTableContext>
  )
}
