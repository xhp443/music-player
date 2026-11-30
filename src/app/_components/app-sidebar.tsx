'use client'

import Link from 'next/link'
import React from 'react'

import { cn } from 'cn'
import { isNull } from 'es-toolkit'
import {
  ChartPieIcon,
  Disc2Icon,
  EighthNotesIcon,
  FolderIcon,
  MicVocalIcon,
  PanelLeftClose,
  PanelLeftOpen,
  ScanSearchIcon,
  SettingsIcon
} from 'lucide-react'
import { usePathname } from 'next/navigation'

import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarGroup,
  SidebarGroupContent,
  SidebarGroupLabel,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  SidebarProvider,
  useSidebar
} from '@/components/ui/sidebar'

/**
 * 侧边栏导航配置
 */
const NAV_GROUPS = [
  {
    title: '音乐',
    items: [
      { icon: <EighthNotesIcon />, title: '歌曲', url: '/song' },
      { icon: <Disc2Icon />, title: '专辑', url: '/album' },
      { icon: <MicVocalIcon />, title: '艺术家', url: '/artist' },
      { icon: <FolderIcon />, title: '文件夹', url: '/folder' }
      // { icon: <ListMusicIcon />, title: '歌单', url: '/playlist' }
    ]
  },
  {
    title: '其他',
    items: [
      { icon: <ChartPieIcon />, title: '统计', url: '/statistics' },
      { icon: <ScanSearchIcon />, title: '扫描', url: '/scan' },
      { icon: <SettingsIcon />, title: '设置', url: '/setting' }
    ]
  }
]

export function AppSidebar() {
  const pathname = usePathname()
  const { open, toggleSidebar } = useSidebar()

  return (
    <Sidebar collapsible="icon">
      <SidebarContent className="mt-2">
        {NAV_GROUPS.map(group => (
          <SidebarGroup key={group.title} className="overflow-clip">
            <SidebarGroupLabel>{group.title}</SidebarGroupLabel>
            <SidebarGroupContent>
              <SidebarMenu className="gap-1">
                {group.items.map(item => (
                  <SidebarMenuItem key={item.title} className="has-focus-visible:z-10">
                    <SidebarMenuButton isActive={pathname === item.url} render={<Link href={item.url} />} tooltip={item.title}>
                      {item.icon}
                      <SidebarMenuButtonText open={open}>{item.title}</SidebarMenuButtonText>
                    </SidebarMenuButton>
                  </SidebarMenuItem>
                ))}
              </SidebarMenu>
            </SidebarGroupContent>
          </SidebarGroup>
        ))}
      </SidebarContent>

      <SidebarFooter>
        <SidebarMenu>
          <SidebarMenuItem>
            <SidebarMenuButton tooltip={open ? '收起' : '展开'} onClick={toggleSidebar}>
              {open ? <PanelLeftClose /> : <PanelLeftOpen />}
              <SidebarMenuButtonText open={open}>{open ? '收起' : '展开'}</SidebarMenuButtonText>
            </SidebarMenuButton>
          </SidebarMenuItem>
        </SidebarMenu>
      </SidebarFooter>
    </Sidebar>
  )
}

export function AppSidebarProvider({ children }: React.PropsWithChildren) {
  const [open, setOpen] = React.useState<boolean | null>(null)

  React.useLayoutEffect(() => {
    // eslint-disable-next-line react-hooks/set-state-in-effect
    setOpen(document.cookie.includes('sidebar_state=true'))
  }, [])

  if (isNull(open)) return null

  return (
    <SidebarProvider
      className="w-auto"
      open={open}
      style={
        {
          '--sidebar-width': '10rem'
        } as React.CSSProperties
      }
      onOpenChange={setOpen}
    >
      {children}
    </SidebarProvider>
  )
}

function SidebarMenuButtonText({
  className,
  open,
  ...props
}: React.ComponentProps<'span'> & {
  open: boolean
}) {
  return (
    <span
      className={cn(
        'text-clip!',
        'opacity-100 transition-all transition-discrete duration-300 starting:opacity-0',
        {
          'hidden opacity-0': !open
        },
        className
      )}
      {...props}
    />
  )
}
