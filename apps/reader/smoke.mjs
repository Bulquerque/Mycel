import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { readFile } from 'node:fs/promises'
import { chromium } from 'playwright'
import { preview } from 'vite'

const server = await preview({ preview: { host: '127.0.0.1', port: 0 } })
let browser
try {
  const base = new URL('/Mycel/reader/', server.resolvedUrls.local[0])
  const json = async path => JSON.parse(await readFile('dist/' + path, 'utf8'))
  const manifest = await json('v1/manifest.json')
  const group = id => manifest.collections.find(collection => collection.id === id).documents[0]
  const spec = group('protocol')
  const history = await json(spec.history)
  const releases = spec.revisions
  assert.equal(releases.length, 23)
  assert.equal(history.nodes.length, releases.length)
  assert.equal(new Set(releases.map(r => r.git_commit)).size, releases.length)
  const git = (...args) => execFileSync('git', ['--no-replace-objects', ...args], { encoding: 'utf8' })
  for (const [i, entry] of releases.entries()) {
    assert.match(entry.git_commit, /^[0-9a-f]{40}$/)
    const node = history.nodes[i]
    assert.equal(node.git_commit, entry.git_commit)
    assert.equal(node.revision_id, entry.id)
    assert.deepEqual(node.parents, i ? [releases[i - 1].id] : [])
    const raw = git('cat-file', 'blob', entry.git_commit + ':' + entry.git_path)
    const view = await json(entry.view)
    assert.equal(view.revision_id, entry.id)
    assert.equal(view.blocks[0].content, raw)
    assert.equal(node.claimed_at + ' ' + entry.git_subject, git('show', '-s', '--format=%at %s', entry.git_commit).trim())
    assert.equal((await json(view.evidence)).objects.length, 2 * (i + 1))
  }
  const revision = group('demo').revisions[0]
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
  await page.goto(base.href)
  const latest = releases.at(-1)
  const source = page.locator('[data-block="blk:source"]')
  assert.equal(await source.textContent(), (await json(latest.view)).blocks[0].content)
  const original = entry => 'https://github.com/MycelLayer/Mycel/blob/' + entry.git_commit + '/' + entry.git_path
  assert.equal(await page.locator('aside a').getAttribute('href'), original(latest))
  assert.ok(!requests.some(url => url.endsWith('.wasm') || url.endsWith('.bin')))
  await page.locator('.verify').click()
  await page.locator('[data-state="passed"]').waitFor()
  if (process.env.SPEC_SCREENSHOT) await page.screenshot({ path: process.env.SPEC_SCREENSHOT })
  const first = releases[0]
  await page.locator('#version').selectOption({ index: releases.length - 1 })
  await page.locator('aside a[href="' + original(first) + '"]').waitFor()
  assert.ok(page.url().includes(encodeURIComponent(first.id)))
  await page.reload()
  assert.equal(await source.textContent(), (await json(first.view)).blocks[0].content)
  await page.setViewportSize({ width: 360, height: 760 })
  assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth))
  await page.setViewportSize({ width: 1280, height: 720 })
  await page.route('**/manifest.json', async route => {
    const response = await route.fetch()
    const catalog = await response.json()
    catalog.collections.find(c => c.id === 'protocol').documents[0].revisions[0].git_commit = '0'.repeat(40)
    await route.fulfill({ response, json: catalog })
  })
  await page.reload()
  await page.locator('.verify').click()
  await page.locator('[data-state="failed"]').waitFor()
  assert.match(await page.getByRole('status').textContent(), /Git/)
  await page.unroute('**/manifest.json')
  await page.route('**/*-evidence.json', async route => {
    const response = await route.fetch()
    const index = await response.json()
    index.objects.splice(-2)
    await route.fulfill({ response, json: index })
  })
  await page.goto(base.href)
  await page.locator('aside a[href="' + original(latest) + '"]').waitFor()
  await page.locator('.verify').click()
  await page.locator('[data-state="failed"]').waitFor()
  await page.unroute('**/*-evidence.json')
  console.log('Rejected changed Git provenance and incomplete ancestry')
  console.log('Git history, native export, browser replay and pinned links agree:', releases.length)
  await page.goto("about:blank")
  requests.length = 0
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
