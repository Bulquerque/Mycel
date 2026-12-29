import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import { chromium } from 'playwright'
import { preview } from 'vite'

const server = await preview({ preview: { host: '127.0.0.1', port: 0 } })
let browser
try {
  const base = new URL('/Mycel/reader/', server.resolvedUrls.local[0])
  const json = async path => JSON.parse(await readFile('dist/' + path, 'utf8'))
  const manifest = await json('v1/manifest.json')
  const revision = manifest.collections[0].documents[0].revisions[0]
  const native = await json(revision.view)
  assert.equal(native.revision_id, revision.id)
  const nested = native.blocks[0].children[0]
  assert.equal(nested.content, '古𠮷野。')
  const fixed = base.href + '#/read/demo/doc%3Aplaces/' +
    encodeURIComponent(revision.id) + '/blk%3Aline'
  browser = await chromium.launch({ executablePath: process.env.CHROMIUM_PATH })
  const page = await browser.newPage()
  page.setDefaultTimeout(12000)
  const requests = []
  page.on('request', request => requests.push(request.url()))
  page.on('pageerror', error => console.error(error))
  await page.goto(fixed)
  const line = page.locator('[data-block="blk:line"]')
  assert.equal(await line.textContent(), nested.content)
  assert.ok(!requests.some(url => url.endsWith('.wasm') || url.endsWith('.bin')))
  await page.locator('.verify').click()
  await page.locator('[data-state="passed"]').waitFor()
  assert.ok(requests.some(url => url.endsWith('.wasm')))
  assert.ok(requests.every(url => url.startsWith(base.href)))
  console.log('Native and WASM replay agree:', native.revision_id, native.state_hash, nested.content)
  if (process.env.READER_SCREENSHOT) await page.screenshot({ path: process.env.READER_SCREENSHOT })

  await page.setViewportSize({ width: 360, height: 760 })
  assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth))
  await page.goto(fixed.replace('blk%3Aline', 'blk%3Amissing'))
  await page.getByRole('alert').waitFor()
  assert.equal(await line.count(), 0)
  await page.goto(fixed)
  await line.waitFor()
  await page.route('**/patch.bin', async route => {
    const response = await route.fetch()
    await route.fulfill({ response, body: (await response.text()).replace('𠮷', '吉') })
  })
  await page.locator('.verify').click()
  await page.locator('[data-state="failed"]').waitFor()
  await page.unroute('**/patch.bin')
  await page.route('**/evidence.json', async route => {
    const response = await route.fetch()
    const index = await response.json()
    index.objects.find(object => object.id.startsWith('patch:')).id = 'patch:wrong'
    await route.fulfill({ response, json: index })
  })
  await page.reload()
  await page.locator('.verify').click()
  await page.locator('[data-state="failed"]').waitFor()
  console.log('Missing block, altered patch and conflicting patch ID rejected')
} finally {
  await browser?.close()
  await server.close()
}
