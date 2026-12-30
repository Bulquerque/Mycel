import { OpenPassage } from './passage-links'
import type { CollectionIndex, Transcription } from './data'

export function SourceLinks({ source }: { source: Transcription }) {
  return <span className="references">
    <a href={source.url}>原文</a><a href={source.notes_url}>編輯紀錄</a>
    {source.upstream_url && <a href={source.upstream_url}>合編本</a>}
    {source.page_url && <a href={source.page_url}>轉錄頁</a>}
    <a href={source.license_url}>CC BY-SA 4.0</a>
  </span>
}

export function Collections({ catalog }: { catalog: CollectionIndex }) {
  const { chapter, protocol } = catalog
  const first = protocol.revisions[0]
  const latest = protocol.revisions[protocol.revisions.length - 1]
  return <main className="catalog">
    <OpenPassage/>
    <div className="shelf">
      <section aria-labelledby="classic">
        <div className="cover landscape" aria-hidden="true"/>
        <div className="book">
          <div className="folio"><span>古籍　／　第一章</span><span>{chapter.editions.length} 種底本</span></div>
          <h2 id="classic">{chapter.title}</h2>
          <p>中文維基文庫轉錄，保留各底本的標點、分行與缺字。</p>
          <div className="open-book">
            <a href={chapter.editions[0].route}>閱讀第一章 <span aria-hidden="true">→</span></a>
            <details>
              <summary aria-label="道德經來源說明">來源說明</summary>
              {chapter.editions.map(({ source, route }) => <div className="note" key={source.id}>
                <h3><a href={route}>{source.label}</a></h3>
                <p>{source.origin}</p>
                <p>{source.credit} {source.transcription}</p>
                <p>{source.rights}</p>
                <SourceLinks source={source}/>
              </div>)}
            </details>
          </div>
        </div>
      </section>
      <section aria-labelledby="spec">
        <div className="cover network" aria-hidden="true"/>
        <div className="book">
          <div className="folio"><span>技術規格　／　協定歷史</span><span>{protocol.revisions.length} 次修訂</span></div>
          <h2 id="spec" lang="en">{protocol.title}</h2>
          <p>從繁中初稿讀到最新匯入的英文版，每一版都能回查原始 Git 提交。</p>
          <div className="open-book">
            <a href={latest.route}>閱讀最新修訂 <span aria-hidden="true">→</span></a>
            <details>
              <summary aria-label="協定歷史來源說明">來源說明</summary>
              <div className="note">
                <h3>{protocol.source.origin}</h3>
                <p lang="en">{protocol.source.transcription}</p>
                <p>保留每次提交的 Markdown 原文與檔案路徑，依 {protocol.source.rights} 授權。</p>
                <p><a href={first.route}>閱讀初稿</a> · <code>{first.path}</code></p>
                <p><a href={'https://github.com/MycelLayer/Mycel/blob/' + latest.commit + '/' + latest.path}>
                  在 GitHub 查看原檔</a> · <code>{latest.commit.slice(0, 7)}</code></p>
                <p lang="en">{latest.subject}</p>
              </div>
            </details>
          </div>
        </div>
      </section>
    </div>
  </main>
}
