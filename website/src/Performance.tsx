import { useState } from 'react'
import { Download } from 'lucide-react'
import data from './performance.csv?raw'
import './performance.css'

const rows = data.trim().split(/\r?\n/).slice(1).map(row => row.split(',').map(Number))
const cores = 20
const last = rows[rows.length-1]
const duration = last[0]-rows[0][0]
const cpu = (last[1]-rows[0][1]) / (duration * 10 * cores)
const samples = rows.slice(1).map(([time,ms,own,total],i) => [
  (ms-rows[i][1]) / ((time-rows[i][0])*10*cores), own/1e6, total/1e6
])
const mean = (index:number) => samples.reduce((sum,row)=>sum+row[index],0)/samples.length
const metrics = [
  {name:'CPU use',unit:'%',value:cpu,description:'Share of the entire processor used by WinIsland.'},
  {name:'Private RAM',unit:' MB',value:mean(1),description:'Physical memory used exclusively by WinIsland.'},
  {name:'Total RAM',unit:' MB',value:mean(2),description:'The whole working set, including private and shared memory.'}
]
export const cpuLabel = cpu.toFixed(2)+'%'

export default function Performance(){
  const [index,setIndex] = useState(0)
  const [sample,setSample] = useState(samples.length-1)
  const metric = metrics[index]
  const values = samples.map(row=>row[index])
  const ceiling = Math.max(...values)*1.12 || 1
  const format = (n:number) => n.toFixed(index ? 1 : 2)+metric.unit
  return <section id="performance" className="wrap section performance">
    <div>
      <span className="version">WinIsland 2.2 · Windows 11</span>
      <h2>Light on<br/><em>your PC.</em></h2>
      <p>WinIsland used {cpuLabel} of total CPU capacity on average in a one-minute background test. Select a measurement and drag across the chart to see each second.</p>
      <p>Built in Rust, the island sleeps between redraws. The visualizer samples audio only when it’s visible and music is playing. System stats stop updating when you close the views that use them.</p>
    </div>
    <div className="measure">
      <div className="metrics" role="group" aria-label="Average resource usage">
        {metrics.map((m,i)=><button key={m.name} aria-pressed={i===index} onClick={()=>setIndex(i)}>
          <span>{m.name}</span><strong>{m.value.toFixed(i ? 1 : 2)}<small>{m.unit}</small></strong>
        </button>)}
      </div>
      <p>{metric.description} Peak {format(Math.max(...values))}.</p>
      <div className="plot">
        {values.map((v,i)=><i aria-hidden="true" key={i} style={{height:100*v/ceiling+'%'}} className={i===sample?'current':''}/>)}
        <input aria-label="Explore recorded samples" type="range" min="1" max={samples.length} value={sample+1} aria-valuetext={`${sample+1} seconds, ${format(values[sample])}`} onChange={e=>setSample(+e.target.value-1)}/>
      </div>
      <div className="reading"><span>0s</span><output>{sample+1}s · {format(values[sample])}</output><span>60s</span></div>
      <details>
        <summary>How we measured</summary>
        <p>One Windows 11 PC with 20 logical processors. We launched the installed release build, left it untouched for at least 10 seconds, then sampled the process for one minute. Results vary with hardware, playback and open panels.</p>
        <p>CPU is process time divided by elapsed time across all 20 logical processors. The chart shows one-second intervals. RAM figures average 60 working-set readings in decimal MB. Private RAM is included in total RAM.</p>
        <a download="winisland-2.2-performance.csv" href={'data:text/csv;charset=utf-8,'+encodeURIComponent(data)}><Download size={16}/>Download measurements</a>
      </details>
    </div>
  </section>
}
