import { useEffect, useRef, useState } from 'react'
import { ChevronUp, Music2, RotateCcw, Search, Timer, Pause, Play, SkipBack, SkipForward } from 'lucide-react'

const tracks = [
  { title: 'Alpine Echoes', notes: [196,294,370,440,494,370,294,220] },
  { title: 'Lake Effect', notes: [165,247,330,392,440,392,330,247] },
  { title: 'First Light', notes: [220,330,415,494,554,494,415,330] }
]

export default function Island() {
  const [open, setOpen] = useState(false)
  const [playing, setPlaying] = useState(false)
  const [index, setIndex] = useState(0)
  const [beat, setBeat] = useState(0)
  const audio = useRef<AudioContext | null>(null)
  const toggle = useRef<HTMLButtonElement>(null)
  const track = tracks[index]
  const [timerView,setTimerView] = useState(false)
  const [remaining,setRemaining] = useState(30)
  const [deadline,setDeadline] = useState(0)

  useEffect(()=>{
    if(!deadline)return
    const id=setInterval(()=>{
      const seconds=Math.max(0,Math.ceil((deadline-Date.now())/1000))
      setRemaining(seconds)
      if(!seconds)setDeadline(0)
    },200)
    return ()=>clearInterval(id)
  },[deadline])

  function toggleTimer(){
    if(!remaining)setRemaining(30)
    setDeadline(deadline ? 0 : Date.now()+(remaining || 30)*1000)
  }

  useEffect(() => {
    if (!playing) return
    const context = audio.current!
    const now = context.currentTime
    const oscillator = context.createOscillator()
    const volume = context.createGain()
    oscillator.frequency.value = track.notes[beat % track.notes.length]
    volume.gain.setValueAtTime(0, now)
    volume.gain.linearRampToValueAtTime(.065, now + .04)
    volume.gain.exponentialRampToValueAtTime(.0001, now + 1.7)
    oscillator.connect(volume).connect(context.destination)
    oscillator.start()
    oscillator.stop(now + 1.75)
    const timer = setTimeout(() => setBeat(b => (b + 1) % 64), 500)
    return () => clearTimeout(timer)
  }, [playing, beat, track])

  function play() {
    const context = audio.current ??= new AudioContext()
    if (playing) void context.suspend()
    else void context.resume()
    setPlaying(!playing)
  }

  function change(delta: number) {
    setIndex((index + tracks.length + delta) % tracks.length)
    setBeat(0)
  }

  return <div className="demo" onKeyDown={e => {
    if (e.key === 'Escape') { setOpen(false); toggle.current?.focus() }
  }}>
    <div className={open ? 'player expanded' : 'player'}>
      <button ref={toggle} className="song" aria-expanded={open} aria-label={open ? 'Collapse player' : timerView ? 'Expand timer' : 'Expand music player'} onClick={() => setOpen(!open)}>
        {timerView ? <>
          <Timer size={28} color="#ffbd66"/>
          <span className="songInfo">{remaining ? '0:'+String(remaining).padStart(2,'0') : 'Time’s up'}{open && <small>30-second timer</small>}</span>
          {open && <ChevronUp size={18}/>}
        </> : <>
        <span className={'cover art' + index}/>
        <span className="songInfo">{track.title}{open && <small>WinIsland Sessions</small>}</span>
        {open ? <ChevronUp size={18}/> : <span className={'bars' + (playing ? ' playing' : '')}>{[9,18,12,22,10].map((n,i) => <i key={i} style={{height:n,animationDelay:i * -.21+'s'}}/>)}</span>}
        </>}
      </button>
      {open && <>
        {timerView ? <progress max={30} value={remaining} aria-label="Seconds remaining"/> :
        <input aria-label="Track position" type="range" min="0" max="63" value={beat} onChange={e => setBeat(+e.target.value)}/>}
        <div className="transport">
          <button aria-label={timerView?'Music controls':'Try a timer'} title={timerView?'Music':'Timer'} onClick={()=>setTimerView(!timerView)}>{timerView?<Music2/>:<Timer/>}</button>
          {timerView ? <>
            <button aria-label="Reset timer" onClick={()=>{setDeadline(0);setRemaining(30)}}><RotateCcw/></button>
            <button aria-label={deadline?'Pause timer':'Start timer'} onClick={toggleTimer}>{deadline?<Pause/>:<Play/>}</button>
          </> : <>
          <button aria-label="Previous track" onClick={()=>change(-1)}><SkipBack/></button>
          <button aria-label={playing ? 'Pause' : 'Play'} onClick={play}>{playing ? <Pause/> : <Play/>}</button>
          <button aria-label="Next track" onClick={()=>change(1)}><SkipForward/></button>
          </>}
          <a href="#search" aria-label="Try WinIsland Search" title="Search" onClick={()=>setOpen(false)}><Search/></a>
        </div>
      </>}
    </div>
    {!open && <span className="hint" aria-hidden="true">
      <svg viewBox="0 0 64 34"><path d="M62 3Q41 35 4 17m11-6L3 17l9 12"/></svg>Try it out
    </span>}
  </div>
}
