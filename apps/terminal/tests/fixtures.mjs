import { preview } from 'vite'
import { join, resolve } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { test as base } from '@playwright/test'
export { expect } from '@playwright/test'

export const test = base.extend({
  terminalURL: [
    async ({}, use) => {
      if (process.env.MARKETWEFT_PORTABLE_ROOT) {
        const root = resolve(process.env.MARKETWEFT_PORTABLE_ROOT)
        const { startTerminal } = await import(pathToFileURL(join(root, 'serve-terminal.mjs')).href)
        const server = await startTerminal(join(root, 'dist'), 0)
        try {
          await use('http://127.0.0.1:' + server.address().port)
        } finally {
          await new Promise((done, fail) => {
            server.close(error => error ? fail(error) : done())
            server.closeAllConnections()
          })
        }
        return
      }
      const root = fileURLToPath(new URL('../', import.meta.url))
      const server = await preview({
        root,
        preview: { host: '127.0.0.1', port: 0, strictPort: true },
      })
      try {
        await use('http://127.0.0.1:' + server.httpServer.address().port)
      } finally {
        await server.close()
      }
    },
    { scope: 'worker' },
  ],
  baseURL: async ({ terminalURL }, use) => {
    await use(terminalURL)
  },
})
