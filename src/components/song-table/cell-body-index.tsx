'use client'

import Image from 'next/image'
import React from 'react'
import useSWR from 'swr'
import z from 'zod'

import { Dialog as DialogPrimitive, DialogRootActions } from '@base-ui/react/dialog'
import { zodResolver } from '@hookform/resolvers/zod'
import { CellContext } from '@tanstack/react-table'
import { convertFileSrc } from '@tauri-apps/api/core'
import { isNotNil, pick, pickBy, uniq } from 'es-toolkit'
import { EllipsisIcon, FilePenLineIcon, ListPlusIcon, PlayIcon } from 'lucide-react'
import { Controller, useForm } from 'react-hook-form'
import { toast } from 'sonner'
import { useShallow } from 'zustand/shallow'

import { DataTableContext, dataTableFeatures } from '@/components/data-table'
import { Button } from '@/components/ui/button'
import { Combobox, ComboboxChip, ComboboxChips, ComboboxChipsInput, ComboboxValue } from '@/components/ui/combobox'
import { Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger } from '@/components/ui/dialog'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger
} from '@/components/ui/dropdown-menu'
import { Field, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field'
import { Input } from '@/components/ui/input'
import { Skeleton } from '@/components/ui/skeleton'
import { usePlayerStore } from '@/store/player'
import { getSongTags, SongTagPatch, updateSongTags } from '@/tauri/song'
import { Song } from '@/tauri/song'

import { SongTableContext } from '.'

interface DialogHandlePayload {
  name: 'tag-form'
  row: CellContext<typeof dataTableFeatures, Song>['row']
}

const handleDialog = DialogPrimitive.createHandle<DialogHandlePayload>()

export function CellBodyIndex({ row }: CellContext<typeof dataTableFeatures, Song>) {
  const rows = React.use(DataTableContext).rows as Song[]

  const { addNext, setPlaylist } = usePlayerStore(useShallow(state => pick(state, ['setPlaylist', 'addNext'])))

  return (
    <div className="relative flex items-center justify-center">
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
              onClick={() => {
                setPlaylist([row.original])
              }}
            >
              <PlayIcon /> 播放
            </DropdownMenuItem>
            <DropdownMenuItem
              onClick={() => {
                addNext(row.original)
                toast.success('已添加到下一首播放')
              }}
            >
              <ListPlusIcon /> 下一首播放
            </DropdownMenuItem>
          </DropdownMenuGroup>
          <DropdownMenuSeparator />
          <DropdownMenuGroup>
            <DropdownMenuItem
              nativeButton
              render={
                <DialogTrigger className="w-full" handle={handleDialog} payload={{ name: 'tag-form', row }}>
                  <FilePenLineIcon /> 编辑标签
                </DialogTrigger>
              }
            />
          </DropdownMenuGroup>
        </DropdownMenuContent>
      </DropdownMenu>
      <span className="tabular-nums group-hover/row:hidden peer-focus-visible:hidden peer-aria-expanded:hidden">
        {String(row.getDisplayIndex() + 1).padStart(String(rows.length).length, '0')}
      </span>
    </div>
  )
}

const CellBodyIndexDialogContext = React.createContext<{
  actions: React.RefObject<DialogRootActions | null>
}>(null!)

/**
 * 弹窗。
 * 不要写在菜单中，否则会重复创建
 */
export function CellBodyIndexDialog() {
  const actionsRef = React.useRef<DialogRootActions>(null)

  const [key, setKey] = React.useState(0)

  return (
    <CellBodyIndexDialogContext value={{ actions: actionsRef }}>
      <Dialog
        actionsRef={actionsRef}
        handle={handleDialog}
        onOpenChangeComplete={newOpen => {
          if (newOpen) return
          setKey(Date.now())
        }}
      >
        {({ payload }) => {
          switch (payload?.name) {
            case 'tag-form':
              return <TagForm key={key} song={payload.row.original} />
            default:
              return (
                <DialogContent>
                  <DialogHeader>
                    <DialogTitle>未匹配的默认弹窗</DialogTitle>
                  </DialogHeader>
                  <Skeleton className="h-8 w-2/3" />
                </DialogContent>
              )
          }
        }}
      </Dialog>
    </CellBodyIndexDialogContext>
  )
}

const formUpdateTagSchema = z.object({
  album: z.string().nonempty().nullish(),
  album_artist: z.string().nonempty().nullish(),
  artist: z.string().array().min(1),
  title: z.string().nonempty(),

  comment: z.string().nonempty().nullish(),
  disk_number: z.number().nullish(),
  disk_total: z.number().nullish(),
  genre: z.string().nonempty().nullish(),
  lyrics: z.string().nonempty().nullish(),
  track_number: z.number().nullish(),
  track_total: z.number().nullish(),
  year: z.string().nonempty().nullish()
})
type FormUpdateTag = AssertContains<SongTagPatch, z.infer<typeof formUpdateTagSchema>>

function TagForm({ song }: { song: Song }) {
  const { onRefresh } = React.use(SongTableContext)
  const { actions } = React.use(CellBodyIndexDialogContext)

  const form = useForm({
    defaultValues: { album: '', album_artist: '', artist: [], title: '' },
    resolver: zodResolver(formUpdateTagSchema)
  })

  const { isLoading } = useSWR(['01a1d59f-f8eb-750d-940b-8e6ccdb29109', song.id], () => getSongTags(song.id), {
    onSuccess: data => {
      const value = pickBy(data, (value, key) => isNotNil(value) && formUpdateTagSchema.keyof().options.includes(key))
      form.setValues(value as z.infer<typeof formUpdateTagSchema>, {
        shouldDirty: false
      })
    }
  })

  const onSubmit = async (data: FormUpdateTag) => {
    try {
      await updateSongTags(song.id, data)
      onRefresh()
      toast.success('保存成功')
      actions.current?.close()
    } catch (error) {
      toast.error(String(error))
    }
  }

  return (
    <DialogContent className="max-w-2xl!">
      <DialogHeader>
        <DialogTitle>音乐标签编辑</DialogTitle>
        <DialogDescription>会修改文件，正在播放的歌曲可能会编辑失败</DialogDescription>
      </DialogHeader>
      <div className="grid grid-cols-2 gap-6">
        {song.cover_path ? (
          <Image
            alt={song.title}
            className="aspect-square w-full rounded-md object-cover dark:brightness-80"
            height={200}
            src={convertFileSrc(song.cover_path)}
            width={200}
          />
        ) : (
          <Skeleton className="aspect-square w-full" />
        )}
        <form
          id="tag-form"
          onKeyDown={event => {
            if (event.key === 'Enter') {
              event.preventDefault()
            }
          }}
          onSubmit={event => {
            void form.handleSubmit(onSubmit)(event)
          }}
        >
          <FieldGroup>
            <Controller
              control={form.control}
              name="title"
              render={({ field, fieldState }) => (
                <Field data-invalid={fieldState.invalid}>
                  <FieldLabel aria-required htmlFor={field.name}>
                    标题
                  </FieldLabel>
                  <Input {...field} aria-invalid={fieldState.invalid} autoComplete="off" id={field.name} />
                  {fieldState.invalid && <FieldError errors={[fieldState.error]} />}
                </Field>
              )}
            />
            <Controller
              control={form.control}
              name="artist"
              render={({ field, fieldState }) => (
                <Field data-invalid={fieldState.invalid}>
                  <FieldLabel aria-required htmlFor={field.name}>
                    艺术家
                  </FieldLabel>
                  <Combobox
                    multiple
                    disabled={field.disabled}
                    value={field.value}
                    onValueChange={value => {
                      form.setValue(field.name, uniq(value), {
                        shouldDirty: true,
                        shouldValidate: form.formState.isSubmitted
                      })
                    }}
                  >
                    <ComboboxChips className="bg-clip-border">
                      <ComboboxValue>
                        {field.value.map(item => (
                          <ComboboxChip key={item}>{item}</ComboboxChip>
                        ))}
                      </ComboboxValue>
                      {!field.disabled && (
                        <ComboboxChipsInput
                          aria-invalid={fieldState.invalid}
                          autoComplete="off"
                          id={field.name}
                          onKeyDown={event => {
                            if (event.key !== 'Enter') return
                            const target = event.target as HTMLInputElement
                            form.setValue(field.name, uniq([...field.value, target.value].filter(Boolean)), {
                              shouldDirty: true,
                              shouldValidate: form.formState.isSubmitted
                            })
                          }}
                        />
                      )}
                    </ComboboxChips>
                  </Combobox>
                  {fieldState.invalid && <FieldError errors={[fieldState.error]} />}
                </Field>
              )}
            />
            <Controller
              control={form.control}
              name="album"
              render={({ field, fieldState }) => (
                <Field data-invalid={fieldState.invalid}>
                  <FieldLabel htmlFor={field.name}>专辑</FieldLabel>
                  <Input {...field} aria-invalid={fieldState.invalid} autoComplete="off" id={field.name} value={field.value ?? undefined} />
                  {fieldState.invalid && <FieldError errors={[fieldState.error]} />}
                </Field>
              )}
            />
            <Controller
              control={form.control}
              name="album_artist"
              render={({ field, fieldState }) => (
                <Field data-invalid={fieldState.invalid}>
                  <FieldLabel htmlFor={field.name}>专辑艺术家</FieldLabel>
                  <Input {...field} aria-invalid={fieldState.invalid} autoComplete="off" id={field.name} value={field.value ?? undefined} />
                  {fieldState.invalid && <FieldError errors={[fieldState.error]} />}
                </Field>
              )}
            />
          </FieldGroup>
        </form>
      </div>
      <DialogFooter>
        <DialogClose
          render={
            <Button className="w-20" variant="outline">
              取消
            </Button>
          }
        />
        <Button className="w-32" disabled={isLoading || form.formState.isSubmitting || !form.formState.isDirty} form="tag-form" type="submit">
          保存
        </Button>
      </DialogFooter>
    </DialogContent>
  )
}
