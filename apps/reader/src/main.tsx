import { useEffect, useState } from 'react'
import { createRoot } from 'react-dom/client'
import { checkPassage, readPassage, ReaderError, type Passage } from './data'
import './reader.css'

function Edition({ passage }: { passage: Passage }) {
  const { selected, data, source, route } = passage
  const [status, setStatus] = useState('idle')
  const [message, setMessage] = useState('在瀏覽器中檢查簽章並重播修訂。')
  const [copy, setCopy] = useState('複製段落連結')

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
      await navigator.clipboard.writeText(new URL(route, location.href).href)
      setCopy('已複製連結')
    } catch {
      setCopy('請複製網址列的連結')
    }
  }

  return <main>
    <section>
      <div className="folio"><span>測試文集　/　地名</span><span>01</span></div>
      <article>
        <small>簽章測試文本</small>
        <h1 data-block={selected.block_id}>{selected.content}</h1>
        <p>虛構範例，僅供檢查文字與版本。</p>
      </article>
      <div className="actions">
        <code>{selected.block_id}</code>
        <button onClick={copyLink}>{copy}</button>
      </div>
    </section>
    <aside>
      <h2>版本資訊</h2>
      <dl>
        <dt>來源</dt><dd>{source.origin} · {source.rights}</dd>
        <dt>修訂識別碼</dt><dd><code>{data.revision_id}</code></dd>
        <dt>狀態雜湊</dt><dd><code>{data.state_hash}</code></dd>
      </dl>
      <button className="verify" disabled={status === 'checking'} onClick={verify}>
        {status === 'checking' ? '驗證中…' : status === 'idle' ? '驗證此版本' : '重新驗證'}
      </button>
      <p role="status" data-state={status}>{message}</p>
    </aside>
  </main>
}

function Reader() {
  const [passage, setPassage] = useState<Passage>()
  const [error, setError] = useState('')
  useEffect(() => {
    let current = 0
    async function load() {
      const request = ++current
      setPassage(undefined)
      setError('')
      try {
        const item = await readPassage(location.hash)
        if (current !== request) return
        if (!location.hash) history.replaceState(null, '', item.route)
        setPassage(item)
      } catch (cause) {
        if (current === request) setError(cause instanceof ReaderError ? cause.message : '無法讀取此段落。')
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
      <small>開發預覽　·　R0.5</small>
    </header>
    {passage ? <Edition key={passage.route} passage={passage}/> :
      error ? <p role="alert">{error} <a href={import.meta.env.BASE_URL}>返回測試文集</a></p> :
      <p>讀取中…</p>}
  </>
}

createRoot(document.getElementById('root')!).render(<Reader/>)
