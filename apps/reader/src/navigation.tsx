import { atLine } from './links'
import { useLayoutEffect, useRef } from 'react'
import type { Passage } from './data'

export function ReadingText({ passage, line }: { passage: Passage, line: number }) {
  const { stops, selected, pinned, transcription } = passage
  const active = stops.findIndex(stop => stop.line === line)
  const target = useRef<HTMLSpanElement>(null)
  const panel = useRef<HTMLElement>(null)
  useLayoutEffect(() => {
    const el = target.current
    if (!el) return
    const page = el.parentElement!
    if (!transcription) page.scrollTop = line ? el.offsetTop - 12 : 0
    if (line && panel.current && el.getBoundingClientRect().bottom > window.innerHeight) {
      panel.current.scrollIntoView({ block: 'start' })
    }
  }, [line, transcription])

  const text = selected.content
  const protocol = !transcription
  const Body = protocol ? 'pre' : 'p'
  const sections = stops.map((stop, index) => ({ ...stop, index })).filter(stop => stop.level === 2)
  const chapter = sections.filter(stop => stop.index <= active).length - 1
  const begin = sections[chapter]?.index ?? 0
  const end = sections[chapter + 1]?.index ?? stops.length
  function jump(index: number) {
    location.hash = index < 0 ? pinned : atLine(pinned, stops[index].line)
  }
  const label = protocol ? '規格目錄' : '第一章段落'
  return <>
    <nav className="outline" aria-label={label} ref={panel}>
      <div className="outline-bar">
        <strong>{label}</strong>
        <button disabled={active < 0} onClick={() => jump(-1)}>回到開頭</button>
        <button disabled={active <= 0} onClick={() => jump(active - 1)}>上一{protocol ? '節' : '段'}</button>
        <button disabled={active + 1 >= stops.length} onClick={() => jump(active + 1)}>下一{protocol ? '節' : '段'}</button>
      </div>
      <select aria-label={protocol ? '選擇章節' : '選擇段落'} value={sections[chapter]?.index ?? -1}
        onChange={event => jump(Number(event.target.value))}>
        <option value={-1}>{protocol ? '全文開頭' : '第一章全文'}</option>
        {sections.map(s => <option key={s.line} value={s.index}>{s.title}</option>)}
      </select>
      {protocol && <select aria-label="選擇小節" disabled={chapter < 0 || end === begin + 1}
        value={active} onChange={event => jump(Number(event.target.value))}>
        <option value={chapter < 0 ? -1 : begin}>
          {chapter < 0 ? '請先選擇章節' : end === begin + 1 ? '本章沒有小節' : '本章開頭'}
        </option>
        {chapter >= 0 && stops.slice(begin + 1, end).map((s, i) =>
          <option key={s.line} value={begin + i + 1}>{'　'.repeat(s.level - 3)}{s.title}</option>)}
      </select>}
    </nav>
    <Body data-block={selected.block_id} tabIndex={0} className="reading-text">
      <span ref={line === 0 ? target : null}>{text.slice(0, stops[0]?.offset)}</span>
      {stops.map((stop, i) => {
        const part = text.slice(stop.offset, stops[i + 1]?.offset)
        const boundary = part.indexOf('\n')
        const split = boundary < 0 ? part.length : boundary
        return <span key={stop.line} ref={i === active ? target : null} data-line={stop.line}
          aria-current={i === active ? 'location' : undefined}>
          <span className="stop-title">{part.slice(0, split)}</span>{part.slice(split)}
        </span>
      })}
    </Body>
  </>
}
