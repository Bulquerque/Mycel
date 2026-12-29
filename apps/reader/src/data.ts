import { z } from 'zod'

const id = z.string().min(1)
const envelope = z.object({ schema: z.literal(1), dataset: id.regex(/^[\w-]+$/) })
const manifest = envelope.extend({
  collections: z.array(z.object({
    id, title: id, sources: z.array(z.object({ id, origin: id, rights: id })),
    documents: z.array(z.object({
      doc_id: id, revisions: z.array(z.object({ id, source_id: id, view: id })),
    })),
  })),
})
const block = z.object({
  block_id: id, block_type: id, content: z.string(),
  get children(): z.ZodArray<typeof block> { return z.array(block) },
})
const identity = envelope.extend({ doc_id: id, revision_id: id })
const view = identity.extend({ blocks: z.array(block), state_hash: id, evidence: id })
const evidence = identity.extend({ objects: z.array(z.object({ id, path: id })).length(2) })
const replay = z.object({
  revision_id: id, recomputed_state_hash: id,
  state: z.object({ doc_id: id, blocks: z.array(block) }),
})

export class ReaderError extends Error {}

async function get(path: string, dataset?: string) {
  if (dataset && (!path.startsWith('v1/' + dataset + '/') ||
      path.split('/').some(s => !/^[\w.-]+$/.test(s) || s === '.' || s === '..'))) {
    throw new ReaderError('資料路徑無效。')
  }
  const response = await fetch(import.meta.env.BASE_URL + path, {
    cache: dataset ? 'default' : 'no-cache', redirect: 'error', credentials: 'omit',
  })
  if (!response.ok) throw new ReaderError('無法讀取資料檔案。')
  return response
}

function flatten(nodes: z.infer<typeof block>[]): z.infer<typeof block>[] {
  return nodes.flatMap(node => [node, ...flatten(node.children)])
}

function unique<T>(items: T[], matches: (item: T) => boolean): T {
  const found = items.filter(matches)
  if (found.length !== 1) throw new ReaderError('找不到唯一對應的版本或段落。')
  return found[0]
}

export async function readPassage(hash: string) {
  const catalog = manifest.parse(await (await get('v1/manifest.json')).json())
  // Only the landing page defaults to the R0.5 nested fixture.
  const route = hash || '#/read/demo/doc%3Aplaces/' +
    encodeURIComponent(catalog.collections[0].documents[0].revisions[0].id) + '/blk%3Aline'
  const parts = route.split('/')
  if (parts.length !== 6 || parts[1] !== 'read') throw new ReaderError('段落連結無效。')
  const [cid, doc, rid, bid] = parts.slice(2).map(decodeURIComponent)
  const collection = unique(catalog.collections, c => c.id === cid)
  const document = unique(collection.documents, d => d.doc_id === doc)
  const revision = unique(document.revisions, r => r.id === rid)
  const source = unique(collection.sources, s => s.id === revision.source_id)
  const data = view.parse(await (await get(revision.view, catalog.dataset)).json())
  if (data.dataset !== catalog.dataset || data.doc_id !== doc || data.revision_id !== rid) {
    throw new ReaderError('資料與指定版本不符。')
  }
  const selected = unique(flatten(data.blocks), b => b.block_id === bid)
  return { route, source, data, selected }
}

export type Passage = Awaited<ReturnType<typeof readPassage>>

export async function checkPassage({ data }: Passage) {
  const index = evidence.parse(await (await get(data.evidence, data.dataset)).json())
  if (index.dataset !== data.dataset || index.revision_id !== data.revision_id ||
      index.doc_id !== data.doc_id) throw new ReaderError('驗證資料與版本不符。')
  const revision = unique(index.objects, o => o.id === data.revision_id)
  const patch = unique(index.objects, o => o.id.startsWith('patch:'))
  const bytes = async (path: string) =>
    new Uint8Array(await (await get(path, data.dataset)).arrayBuffer())
  const [rev, ops, core] = await Promise.all([
    bytes(revision.path), bytes(patch.path), import('./wasm/reader_export'),
  ])
  await core.default()
  const result = replay.parse(JSON.parse(core.verify(rev, ops, patch.id)))
  if (result.revision_id !== data.revision_id || result.state.doc_id !== data.doc_id ||
      result.recomputed_state_hash !== data.state_hash ||
      JSON.stringify(result.state.blocks) !== JSON.stringify(data.blocks)) {
    throw new ReaderError('重播結果與顯示的版本不符。')
  }
  return result
}
