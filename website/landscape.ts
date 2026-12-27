import {createCanvas} from '@napi-rs/canvas'
import {writeFileSync} from 'node:fs'

const canvas=createCanvas(2200,1400)
function paint() {
  const ctx = canvas.getContext("2d")
  if (!ctx) return
  const w = canvas.width
  const h = canvas.height
  let seed = 113
  const random = () => (seed = Math.imul(1664525, seed) + 1013904223 >>> 0) / 4294967296
  const horizon = 1070
  const sky = ctx.createLinearGradient(0,0,0,horizon)
  sky.addColorStop(0,"#88c6f5")
  sky.addColorStop(.52,"#d1ebfa")
  sky.addColorStop(.91,"#ffefd6")
  ctx.fillStyle = sky
  ctx.fillRect(0,0,w,h)
  function cloud(x:number,y:number,width:number,scale:number) {
    ctx.save()
    ctx.translate(x,y)
    ctx.scale(width/500,scale)
    for(let i=0;i<240;i++){
      const dx = random()*500
      const top = 12+60*Math.exp(-((dx-172)**2)/6400)+32*Math.exp(-((dx-310)**2)/2800)
      ctx.fillStyle = "rgba(255,255,248,.09)"
      ctx.beginPath()
      ctx.ellipse(dx,-random()*top,random()*60+8,random()*top*.56,0,0,Math.PI*2)
      ctx.fill()
    }
    ctx.restore()
  }
  cloud(-155,440,620,1.26)
  cloud(210,486,410,.3)
  cloud(1690,356,660,.92)
  cloud(1490,413,420,.17)
  cloud(32,192,380,.24)
  cloud(1770,570,540,.52)
  function ridge(points:number[],rough:number,top:string,base:string,pines=0){
    const line = new Float32Array(w)
    const span = (w-1)/(points.length-1)
    for(let i=0;i<w;i++){
      const k = Math.min(points.length-2,Math.floor(i/span))
      line[i] = points[k]+(points[k+1]-points[k])*(i/span-k)
    }
    for(let period=120;period>=1;period/=2){
      let a=random()-.5,b=random()-.5
      for(let i=0;i<w;i++){
        if(i%period<1){a=b;b=random()-.5}
        line[i]+=(a+(b-a)*(i%period/period))*rough
      }
      rough*=.61
    }
    const fill=ctx.createLinearGradient(0,Math.min(...points),0,horizon)
    fill.addColorStop(0,top)
    fill.addColorStop(1,base)
    ctx.fillStyle=fill
    ctx.beginPath()
    ctx.moveTo(0,h)
    for(let x=0;x<w;x++)ctx.lineTo(x,line[x])
    ctx.lineTo(w,h)
    ctx.fill()
    if(pines)for(let x=0;x<w;x+=1+Math.floor(random()*pines*.22)){
      if(line[x]>horizon+pines)continue
      const size=(.2+random()*.85)*pines
      ctx.beginPath()
      ctx.moveTo(x,line[x]-size)
      for(const side of [-1,1]){
        for(let i=1;i<=14;i++){
          const y=line[x]-size+i*size/13
          ctx.lineTo(x+side*size*i*(.006+random()*.007),y)
          ctx.lineTo(x+side*size*i*.004,y-size/22)
        }
        ctx.lineTo(x,line[x]+size*.18)
        ctx.lineTo(x,line[x]-size)
      }
      ctx.fill()
    }
  }
  ridge([560,680,615,786,730,845,920,870,933,855,732,805,665,580,620],75,"#83afcc","#e5e9dd")
  ridge([720,675,800,858,946,966,1006,944,918,835,826,638,510],53,"#558cb6","#c0d8dd")
  ridge([590,752,783,890,944,1002,1050,1090,1045,973,930,795,688],46,"#3774a0","#8eb8cf",9)
  ridge([746,850,887,986,1030,1081,1130,1100,1044,1005,925,842,755],32,"#21577c","#5b95ac",25)
  ridge([866,933,986,1070,1120,1200,1200,1160,1110,1045,990,911,861],21,"#123957","#255c71",58)
  const water=ctx.createLinearGradient(0,horizon,0,h)
  water.addColorStop(0,"#d3e2dd")
  water.addColorStop(.3,"#89bacc")
  water.addColorStop(1,"#356982")
  ctx.fillStyle=water
  ctx.fillRect(0,horizon,w,h-horizon)
  for(let i=0;i<330;i++){
    const shift=Math.floor((random()-.5)*(8+i*.3))
    ctx.globalAlpha=.48
    ctx.drawImage(canvas,0,horizon-i-1,w,1,shift,horizon+i,w,1)
  }
  ctx.globalAlpha=1
  for(let i=0;i<3200;i++){
    const y=random()**1.5
    ctx.fillStyle=random()>.35?"#faffff33":"#1143651f"
    ctx.fillRect(random()*w,horizon+y*330,random()*(20+65*y),.4+y*1.6)
  }
  ridge([1000,1120,1210,1325,1460,1580,1600,1520,1460,1360,1290,1180,1060],45,"#10374c","#11374b",110)
  ridge([1190,1310,1380,1510,1600,1700,1700,1700,1560,1500,1400,1310,1260],35,"#072332","#072332",214)
  ctx.fillStyle="#15374b"
  for (const [x,y,size] of [[1690,410,14],[1750,381,9],[1810,410,7],[1650,455,8],[1733,440,6]]) {
    ctx.save()
    ctx.translate(x,y)
    ctx.scale(size,size)
    ctx.rotate(random()*.4-.2)
    ctx.beginPath()
    ctx.moveTo(-1,-.38)
    ctx.quadraticCurveTo(-.52,-.45,0,0)
    ctx.quadraticCurveTo(.47,-.5,1,-.44)
    ctx.quadraticCurveTo(.42,-.33,0,.24)
    ctx.quadraticCurveTo(-.32,-.17,-1,-.38)
    ctx.fill()
    ctx.restore()
  }
  const frame=ctx.getImageData(0,0,w,h)
  for(let i=0;i<frame.data.length;i+=4){
    const n=(random()-.5)*12
    for(let c=0;c<3;c++)frame.data[i+c]+=n
  }
  ctx.putImageData(frame,0,0)
}

paint()
writeFileSync('public/alpine.webp', canvas.toBuffer('image/webp', 92))
