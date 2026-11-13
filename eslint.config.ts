import { nextJsConfig } from '@xhp443/eslint-config'
import { defineConfig, globalIgnores } from 'eslint/config'

export default defineConfig([globalIgnores(['*.mjs', 'src-tauri/**', 'src/components/ui/**', 'src/hooks/use-mobile.ts']), nextJsConfig])
