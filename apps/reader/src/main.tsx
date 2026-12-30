import { useEffect, useState } from 'react'
import { createRoot } from 'react-dom/client'
import { checkPassage, collectionIndex, readManifest, readPassage, ReaderError, type CollectionIndex, type Passage } from './data'
import { Collections, SourceLinks } from './collections'
import { ReadingText } from './navigation'
import './reader.css'
import './collections.css'

function Edition({ passage, line }: { passage: Passage, line: number }) {
  const { selected, data, source, route, pinned, revision, versions, profiles, decision } = passage
  const citation = line ? pinned + '?line=' + line : pinned
  const commit = revision.git_commit
  const edition = passage.transcription
  const position = versions.findIndex(item => item.id === revision.id)
  const [status, setStatus] = useState('idle')
  const [message, setMessage] = useState('在瀏覽器中檢查簽章並重播修訂。')
  const [copy, setCopy] = useState('複製段落連結')

  useEffect(() => setCopy('複製段落連結'), [citation])

  async function verify() {
    setStatus('checking')
    setMessage('正在驗證簽章與文字…')
    try {
      await checkPassage(passage)
      setStatus('passed')
      setMessage('簽章有效，重播文字與狀態雜湊相符。')
    } catch (error) {
      setStatus('failed')
      setMessage(error instanceof ReaderError ? error.message : '無法驗證這個版本，請檢查資料或重試。')
    }
  }

  async function copyLink() {
    try {
      await navigator.clipboard.writeText(new URL(citation, location.href).href)
      setCopy('已複製連結')
    } catch {
      setCopy('請手動複製固定連結')
    }
  }

  const actions = <div className="actions">
    <a href={citation}><code>{selected.block_id}</code> 固定連結</a>
    <button onClick={copyLink}>{copy}</button>
  </div>
  return <main className={commit ? 'protocol' : undefined}>
    {commit ? <section>
      <div className="folio"><span>協定歷史　/　{revision.git_path}</span>
        <span>{position + 1} / {versions.length}</span>
      </div>
      <h1>Mycel Protocol</h1>
      <label htmlFor="version">選擇修訂版本</label>
      <select id="version" value={route} onChange={event => { location.hash = event.target.value }}>
        {versions.slice().reverse().map(item =>
          <option value={item.route} key={item.id}>{item.git_commit?.slice(0, 7)} · {item.git_subject}</option>)}
      </select>
      {actions}
      <ReadingText passage={passage} line={line}/>
    </section> : edition ? <section className="chapter">
      <div className="folio"><span>道德經　/　第一章</span><span>數位轉錄</span></div>
      <label htmlFor="edition">選擇底本</label>
      <select id="edition" value={route} onChange={event => { location.hash = event.target.value }}>
        {versions.map(item => <option value={item.route} key={item.id}>{item.label}</option>)}
      </select>
      <h1>{edition.label}</h1>
      <ReadingText passage={passage} line={line}/>
      {actions}
    </section> : <section>
      <div className="folio"><span>測試文集　/　地名</span><span>共用修訂史</span></div>
      <nav className="groups" aria-label="虛構團體">
        <a href={versions[0].route} aria-current={!decision && position === 0 ? 'page' : undefined}>共同原稿</a>
        {profiles.map(p => <a key={p.id} href={p.route}
          aria-current={p.id === decision?.profile_id ? 'page' : undefined}>{p.label}</a>)}
      </nav>
      <article>
        <small>{decision ? decision.label + ' 的選擇' : '固定版本'}</small>
        <h1 data-block={selected.block_id}>{selected.content}</h1>
        {decision ? <p>{decision.rules}<br/>{decision.reason}</p> :
          <p>這是虛構地名範例。選擇校讀社，比較兩組對同一份原稿的修訂。</p>}
      </article>
      {actions}
    </section>}
    <aside>
      <h2>版本資訊</h2>
      <dl>
        <dt>來源</dt><dd>{source.origin}{!edition && ' · ' + source.rights}</dd>
        {edition && <>
          <dt>轉錄與署名</dt>
          <dd>{edition.credit} {edition.transcription}</dd>
          <dd><SourceLinks source={edition}/></dd>
          <dt>再利用</dt><dd>{edition.rights}</dd>
        </>}
        {commit && <>
          <dt>Git 提交</dt>
          <dd><a href={'https://github.com/MycelLayer/Mycel/blob/' + commit + '/' + revision.git_path}>
            <code>{commit}</code></a></dd>
          <dd>{revision.git_subject}</dd>
        </>}
        <dt>修訂識別碼</dt><dd><code>{data.revision_id}</code></dd>
        <dt>狀態雜湊</dt><dd><code>{data.state_hash}</code></dd>
      </dl>
      <button className="verify" disabled={status === 'checking'} onClick={verify}>
        {status === 'checking' ? '驗證中…' : status === 'idle' ? '驗證此版本' : '重新驗證'}
      </button>
      <p role="status" data-state={status}>{message}</p>
      {edition && <p>簽章可驗證匯入的轉錄與來源紀錄，無法證明古籍真偽。</p>}
      {decision && <p>此處驗證修訂與文字。團體選擇由匯出時的 Core 計算。</p>}
      {commit && <p>簽章來自 Mycel 匯入程序，無法證明原始 Git 作者的身分。</p>}
    </aside>
  </main>
}

function Reader() {
  const [passage, setPassage] = useState<Passage>()
  const [line, setLine] = useState(0)
  const [catalog, setCatalog] = useState<CollectionIndex>()
  const [error, setError] = useState('')
  useEffect(() => {
    let current = 0
    let loaded: Passage | undefined
    // All fragment changes in this tab resolve against the same published dataset.
    const manifest = readManifest()
    async function load() {
      const request = ++current
      const [hash, locator, ...extra] = location.hash.split('?')
      if (loaded?.route !== hash) setPassage(undefined)
      setCatalog(undefined)
      setError('')
      try {
        const data = await manifest
        if (current !== request) return
        if (locator !== undefined && (!hash.startsWith('#/read/') || extra.length || !/^line=[1-9]\d*$/.test(locator))) {
          throw new ReaderError('段落位置無效。')
        }
        const line = locator ? Number(locator.slice(5)) : 0
        if (!hash) {
          loaded = undefined
          setCatalog(collectionIndex(data))
          document.title = 'Mycel Reader · 文集目錄'
          window.scrollTo(0, 0)
          return
        }
        const item = loaded?.route === hash ? loaded : await readPassage(hash, data)
        if (current !== request) return
        if (line && !item.stops.some(stop => stop.line === line)) {
          throw new ReaderError('這個版本找不到指定的章節或段落。')
        }
        if (hash !== item.route) history.replaceState(null, '', item.route)
        if (loaded !== item) window.scrollTo(0, 0)
        loaded = item
        setLine(line)
        document.title = 'Mycel Reader · ' + (item.transcription?.label ?? (item.revision.git_commit ? '協定歷史' : '地名'))
        setPassage(item)
      } catch (cause) {
        if (current !== request) return
        setPassage(undefined)
        setError(cause instanceof ReaderError ? cause.message : '無法讀取文集或段落。')
      }
    }
    void load()
    window.addEventListener('hashchange', load)
    return () => { current++; window.removeEventListener('hashchange', load) }
  }, [])
  return <>
    <header>
      <a href={import.meta.env.BASE_URL}>
        <svg aria-hidden="true" viewBox="0 0 36 36" width="36" height="36">
          <path d="M18 31V16M18 24L6 12M18 24L30 12" stroke="currentColor" strokeWidth="2" fill="none"/>
          <circle cx="6" cy="12" r="4"/><circle cx="30" cy="12" r="4"/><circle cx="18" cy="8" r="5"/>
        </svg>Mycel <span>Reader</span>
      </a>
      <nav aria-label="文集">
        <a href={import.meta.env.BASE_URL} aria-current={catalog ? 'page' : undefined}>文集目錄</a>
        <a href="#/daodejing" aria-current={passage?.cid === 'daodejing' ? 'page' : undefined}>道德經</a>
        <a href="#/protocol" aria-current={passage?.cid === 'protocol' ? 'page' : undefined}>協定歷史</a>
        <a href="#/demo" aria-current={passage?.cid === 'demo' ? 'page' : undefined}>測試文集</a>
      </nav>
    </header>
    {catalog ? <Collections catalog={catalog}/> : passage ? <Edition key={passage.route} passage={passage} line={line}/> :
      error ? <p role="alert">{error} <a href={import.meta.env.BASE_URL}>返回首頁</a></p> :
      <p>讀取中…</p>}
  </>
}

createRoot(document.getElementById('root')!).render(<Reader/>)
