'use client'

import React from 'react'

import { cn } from 'cn'
import { EllipsisIcon, PlayIcon } from 'lucide-react'
import { useAsyncFn } from 'react-use'

import { DataTableContext } from '@/components/data-table'
import { Button } from '@/components/ui/button'
import { DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuTrigger } from '@/components/ui/dropdown-menu'
import { Spinner } from '@/components/ui/spinner'
import { usePlayerStore } from '@/store/player'
import { Song } from '@/tauri/song'

import { SongTableContext } from '.'

export function CellHeaderIndex() {
  const rows = React.use(DataTableContext).rows as Song[]
  const { playAll } = React.use(SongTableContext)

  const setPlaylist = usePlayerStore(state => state.setPlaylist)

  const [{ loading }, handlePlayAll] = useAsyncFn(async () => {
    if (playAll) {
      await playAll()
      return
    }

    setPlaylist(rows)
  }, [playAll, rows, setPlaylist])

  const hasItems = rows.length > 0

  return (
    <div className="relative flex items-center justify-center">
      {hasItems && (
        <DropdownMenu>
          <DropdownMenuTrigger
            render={
              <Button
                aria-label="菜单"
                className="peer absolute opacity-100 transition-none not-group-hover/row:opacity-0 focus-visible:opacity-100 aria-expanded:opacity-100"
                size="icon"
                variant="ghost"
              >
                <EllipsisIcon />
              </Button>
            }
          />
          <DropdownMenuContent side="right">
            <DropdownMenuGroup>
              <DropdownMenuItem
                disabled={loading}
                onClick={() => {
                  void handlePlayAll()
                }}
              >
                {loading ? <Spinner /> : <PlayIcon />} 播放全部
              </DropdownMenuItem>
            </DropdownMenuGroup>
          </DropdownMenuContent>
        </DropdownMenu>
      )}
      <span
        className={cn('tabular-nums', {
          'group-hover/row:hidden peer-focus-visible:hidden peer-aria-expanded:hidden': hasItems
        })}
      >
        #
      </span>
    </div>
  )
}
