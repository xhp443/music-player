import { NextConfig } from 'next'

const isProd = process.env.NODE_ENV === 'production'
const internalHost = process.env.TAURI_DEV_HOST ?? 'localhost'

export default {
  assetPrefix: isProd ? undefined : `http://${internalHost}:3000`,
  output: 'export',
  reactCompiler: true,
  devIndicators: {
    position: 'bottom-right'
  },
  images: {
    unoptimized: true
  }
} satisfies NextConfig
