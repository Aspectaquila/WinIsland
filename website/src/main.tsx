import { useState } from 'react'
import { createRoot } from 'react-dom/client'
import { ArrowDown, ArrowUp, ArrowUpRight, ChevronLeft, ChevronRight, Download, Menu, CloudSun, Music2, Plus, SlidersHorizontal, Timer, Volume2, X } from 'lucide-react'
import { SiGithub } from '@icons-pack/react-simple-icons'
import AnimatedContent from './AnimatedContent'
import Island from './Island'
import SearchDemo from './SearchDemo'
import Performance, {cpuLabel} from './Performance'
import icon from '../assets/icon.svg'
import './style.css'

const repo = 'https://github.com/Aspectaquila/WinIsland'
const download = repo + '/releases/latest/download/WinIslandSetup.exe'
const assets = import.meta.glob<string>(['../assets/shots/{island,notch}-{exp,lyrics,timer,hud,idle}.png','../assets/shots/panel-*.png','../assets/setup-*.png'], { eager:true, query:'?url', import:'default' })
const picture = (name:string) => assets['../assets/'+name+'.png']
const links = ['Features','Search','Performance','Settings','Install','FAQ']
const features = [
  { title:'Music controls', icon:Music2, shot:'exp', text:'Play, pause and skip tracks without switching windows. Pick the source when Spotify and your browser are both playing.' },
  { title:'Synced lyrics', icon:SlidersHorizontal, shot:'lyrics', text:'Follow the words as they’re sung. WinIsland looks up synced lyrics on LRCLIB and saves them on your PC.' },
  { title:'Live timers', icon:Timer, shot:'timer', text:'Start a countdown and keep the time left in view while you work.' },
  { title:'Volume', icon:Volume2, shot:'hud', text:'Tap a volume key to see the level, then watch the island return to your music.' },
  { title:'Time and weather', icon:CloudSun, shot:'idle', text:'Check the time and local temperature even when nothing is playing.' }
]
const steps = ['Welcome','Choose a layout','Install location','Preferences','Installation','Finish']
const answers = [
  ['Is WinIsland free?', 'Yes. WinIsland is free to use, with no account or subscription. The source code is on GitHub.'],
  ['What do I need to run it?', 'A 64-bit PC running Windows 11. Setup installs WinIsland for your Windows account without requiring administrator rights.'],
  ['Which music apps work?', 'WinIsland reads the Windows media controls. Spotify, Media Player, supported browsers playing YouTube and other compatible players appear automatically.'],
  ['How does lyric lookup work?', 'WinIsland sends the song title, artist, album and duration to LRCLIB. Results are cached locally. You can turn lookup off in Music & Lyrics.'],
  ['Can I change the layout after installing?', 'Yes. Press Ctrl + Alt + F to open Settings and switch between Dynamic Island and Dynamic Notch.'],
  ['What do the privacy dots mean?', 'The green and orange indicators show when the camera or microphone is active.'],
  ['What happens in fullscreen?', 'WinIsland sits on the main display and hides when a fullscreen game or video takes over that display.'],
  ['Does it run in the background?', 'Yes. The native Rust app listens for Windows events and pauses rendering when the island is idle. You can exit from the system tray.'],
  ['How do I uninstall it?', 'Open Windows Settings, go to Apps, then Installed apps. Find WinIsland and select Uninstall. You can keep your settings for later.']
]

function Brand(){
  return <a className="brand" href="#top"><img src={icon} width="40" height="40" alt=""/>WinIsland</a>
}

function DownloadLink(){
  return <a className="primary" href={download}><Download size={20}/>Download for Windows</a>
}

function Header(){
  const [menu,setMenu]=useState(false)
  return <header className="wrap" onKeyDown={e=>{if(e.key==='Escape')setMenu(false)}}>
    <Brand/>
    <nav id="nav" className={menu?'visible':''}>{links.map(label=><a key={label} href={'#'+label.toLowerCase()} onClick={()=>setMenu(false)}>{label}</a>)}</nav>
    <a className="source" href={repo}><SiGithub aria-hidden="true" size={19}/>GitHub<ArrowUpRight size={16}/></a>
    <button className="menu" aria-label="Toggle navigation" aria-controls="nav" aria-expanded={menu} onClick={()=>setMenu(!menu)}>{menu?<X/>:<Menu/>}</button>
  </header>
}

function Hero(){
  return <section className="hero" id="top">
    <Header/>
    <AnimatedContent className="intro" trigger="mount" distance={12} duration={.7} stagger={.065}>
      <h1>Dynamic Island<br/><em>for Windows.</em></h1>
      <p>Music, timers and live updates, right at the top of your screen.</p>
      <DownloadLink/>
      <span className="compatibility">Free for Windows 11 · <a className="perfLink" href="#performance">{cpuLabel} CPU in testing</a></span>
    </AnimatedContent>
    <Island/>
    <a className="scroll" href="#features" aria-label="Explore features"><ArrowDown size={20}/></a>
  </section>
}

function Tour(){
  const [layout,setLayout]=useState('island')
  const [active,setActive]=useState(0)
  const [tab,setTab]=useState('overview')
  const item=features[active]
  return <>
    <section className="wrap section" id="features">
      <AnimatedContent distance={20} duration={.55}>
        <div className="row heading" id="looks">
          <h2>One island.<br/><em>Two layouts.</em></h2>
          <div className="switch" aria-label="Island layout" role="group">
            {['island','notch'].map(name=><button key={name} aria-pressed={layout===name} onClick={()=>setLayout(name)}><i className={name}/>{name==='island'?'Island':'Notch'}</button>)}
          </div>
        </div>
        <div className="tour">
          <div className="screen">
            <img className={layout} data-view={item.shot} key={layout+item.shot} loading="lazy" src={picture('shots/'+layout+'-'+item.shot)} alt={layout+' preview showing '+item.title}/>
          </div>
          <div className="features">
            {features.map(({title,text,icon:Icon},i)=><div key={title}>
              <button aria-expanded={i===active} onClick={()=>setActive(i)}><Icon size={21}/>{title}<ChevronRight size={18}/></button>
              {i===active && <p>{text}</p>}
            </div>)}
          </div>
        </div>
      </AnimatedContent>
    </section>
    <SearchDemo/>
    <Performance/>
    <section id="settings">
      <div className="wrap section">
        <h2>Make it <em>yours.</em></h2>
        <p>Preview version 2.2.0 below. Press <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>F</kbd> to open Settings.</p>
        <div className="switch" role="group" aria-label="Settings preview">
          {['overview','island','music'].map((name,i)=><button key={name} aria-pressed={tab===name} onClick={()=>setTab(name)}>{['Overview','Island','Music & Lyrics'][i]}</button>)}
        </div>
        <AnimatedContent duration={.55} distance={24}>
          <img className="settingsImage" width="1146" height="813" loading="lazy" src={picture('shots/panel-'+layout+'-'+tab)} alt={'WinIsland '+tab+' settings'}/>
        </AnimatedContent>
      </div>
    </section>
    <Setup layout={layout}/>
  </>
}

function Setup({layout}:{layout:string}){
  const [step,setStep]=useState(0)
  return <section className="wrap section setup" id="install">
    <div><h2>Set up<br/><em>WinIsland.</em></h2>
      <p>Run WinIslandSetup.exe, pick your layout and choose whether WinIsland starts with Windows. No administrator access required.</p>
      <DownloadLink/>
    </div>
    <div className="wizard">
      <img width="880" height="580" src={picture(step===1 && layout==='island' ? 'setup-1-ios' : 'setup-'+step)} loading="lazy" alt={steps[step]+' in WinIsland Setup 2.2.0'}/>
      <div className="row"><button aria-label="Previous setup step" disabled={!step} onClick={()=>setStep(step-1)}><ChevronLeft/></button>
      <span aria-live="polite">{step+1} / {steps.length}　{steps[step]}</span>
      <button aria-label="Next setup step" disabled={step===steps.length-1} onClick={()=>setStep(step+1)}><ChevronRight/></button></div>
    </div>
  </section>
}

function App(){
  return <>
    <a href="#features" className="skip">Skip to features</a>
    <main>
      <Hero/>
      <Tour/>
      <section id="faq" className="wrap section faq">
        <div><h2>Good to <em>know.</em></h2><a className="issue" href={repo+'/issues'}>Ask on GitHub <ArrowUpRight size={17}/></a></div>
        <div>{answers.map(([q,a])=><details key={q}><summary>{q}<Plus size={19}/></summary><p>{a}</p></details>)}</div>
      </section>
    </main>
    <footer><div className="wrap row"><Brand/><a href={repo}>Source code</a><a href={download}>Download</a><a href="#top" aria-label="Back to top"><ArrowUp size={20}/></a></div></footer>
  </>
}

createRoot(document.getElementById('root')!).render(<App/>)
