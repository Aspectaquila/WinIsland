import { useRef, useState } from 'react'
import { ArrowLeft, FileText, Folder, Image, Search, Settings, X } from 'lucide-react'
import './search.css'
import mark from '../../branding/launcher.svg'
import settings from '../assets/shots/panel-island-overview.png'

const items = [
  { name: 'WinIsland Settings', kind: 'App', icon: Settings, image: settings },
  { name: 'Alpine trip', kind: 'Folder', icon: Folder },
  { name: 'Alpine lake.webp', kind: 'File', icon: Image, image: import.meta.env.BASE_URL+'alpine.webp', folder: 'Alpine trip' },
  { name: 'Packing list.txt', kind: 'File', icon: FileText, folder: 'Alpine trip', text: 'Camera, spare batteries, warm socks, trail map and a flask of coffee.' },
  { name: 'Shortcuts.txt', kind: 'File', icon: FileText, text: 'Ctrl + Alt + Space opens WinIsland Search. Ctrl + Alt + F opens Settings.' }
]
type Item = typeof items[number]

export default function SearchDemo(){
  const input = useRef<HTMLInputElement>(null)
  const [query, setQuery] = useState('')
  const [active, setActive] = useState(0)
  const [preview, setPreview] = useState<Item>()
  const [folder, setFolder] = useState('')
  const key = query.trim().toLowerCase()
  const rank = (item:Item) => {
    const name = item.name.toLowerCase()
    return name === key ? 0 : name.startsWith(key) ? 1 : 2
  }
  const results = items.filter(item => (!folder || item.folder === folder) &&
    key.split(/\s+/).every(word => item.name.toLowerCase().includes(word)))
    .sort((a,b) => rank(a)-rank(b))
  const selected = results[active]

  function update(value:string){
    setQuery(value)
    setActive(0)
    setPreview(undefined)
  }

  function focus(){
    input.current?.focus({preventScroll:true})
  }

  function open(item:Item){
    if(item.kind === 'Folder'){
      setFolder(item.name)
      update('')
    }else setPreview(item)
    focus()
  }

  function back(){
    if(preview) setPreview(undefined)
    else if(query) update('')
    else setFolder('')
    focus()
  }

  return <section className="wrap section searchDemo" id="search">
    <div>
      <span className="version">Version 2.2 preview</span>
      <h2>WinIsland<br/><em>Search.</em></h2>
      <p>Find apps, files and folders with <span className="keys"><kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>Space</kbd></span>. Press Enter to open a result.</p>
      <p>Try the sample files here. Your computer stays private.</p>
      <div className="examples">{['Alpine','Settings','txt'].map(word=>
        <button key={word} onClick={()=>{setFolder('');update(word);focus()}}><Search size={14}/>{word}</button>
      )}</div>
    </div>
    <div className="launcher">
      <div className="searchField">
        {preview || folder ? <button aria-label="Back to results" onClick={()=>{if(!preview) update('');setFolder(preview ? folder : '');setPreview(undefined);focus()}}><ArrowLeft size={20}/></button> : <img alt="" src={mark}/>}
        <input ref={input} aria-label="Search sample apps, files and folders" role="combobox" aria-controls="sample-results" aria-expanded={!preview}
          aria-activedescendant={selected && !preview ? 'hit-'+active : undefined} autoComplete="off" spellCheck={false}
          placeholder={folder ? 'Search '+folder : 'Search apps, files and folders'} value={query} onChange={e=>update(e.target.value)}
          onKeyDown={e=>{
            if(e.nativeEvent.isComposing)return
            if(e.key==='Escape'){back();return}
            if(preview || !selected)return
            if(e.key==='Enter') open(selected)
            if(e.key==='ArrowDown' || e.key==='ArrowUp'){
              e.preventDefault()
              setActive((active+(e.key==='ArrowDown'?1:-1)+results.length)%results.length)
            }
          }}/>
        {(preview || query || folder) && <button aria-label="Dismiss search or preview" onClick={back}><X size={18}/></button>}
      </div>
      <div id="sample-results" className="matches" role="listbox" aria-label="Sample results" hidden={!!preview}>
        {results.map((item,i)=><div key={item.name} role="option" aria-selected={i===active} id={'hit-'+i}
          onClick={()=>open(item)}><item.icon size={19}/>{item.name}<small>{item.kind}</small></div>)}
        {!results.length && <p>No matches. Try “Alpine”.</p>}
      </div>
      {preview && <div className="samplePreview" aria-live="polite">
        {preview.image ? <img src={preview.image} alt={preview.name}/> : <div><strong>{preview.name}</strong><p>{preview.text}</p></div>}
      </div>}
      <div className="searchStatus"><span>{preview?.name ?? (folder || 'WinIsland Search')}</span>
        {preview ? <button onClick={back}>Esc　Back</button> : selected && <><span>↑ ↓　Select</span><button onClick={()=>open(selected)}>Enter　Open</button></>}
      </div>
    </div>
  </section>
}
