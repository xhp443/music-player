import React from 'react'

import { cn } from 'cn'

export function GridLayout({ children }: React.PropsWithChildren) {
  return (
    <div
      className={cn(
        'no-scrollbar grid scroll-fade-y auto-rows-max overflow-y-auto p-px',
        'grid-cols-[repeat(auto-fill,minmax(9rem,1fr))] gap-4',
        'xl:grid-cols-[repeat(auto-fill,minmax(14rem,1fr))] xl:gap-6'
      )}
    >
      {children}
    </div>
  )
}
