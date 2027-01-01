// SPDX-License-Identifier: Apache-2.0
// Original front elevations. Run manually with node and rsvg-convert to refresh
// checked-in PNGs. No build-time or runtime dependency on either program.
import { execFileSync } from 'node:child_process'
import { mkdtempSync, writeFileSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { fileURLToPath } from 'node:url'

const finishes = {
    spacegray: ['#34363a','#a7acb4'], black: ['#191b20','#787d86'],
    gold: ['#ad7951','#ffe5bb'], silver: ['#767e88','#f5f8ff'],
    white: ['#838892','#ffffff'], red: ['#791126','#ff4e54']
}
const metal = ['spacegray','silver','gold']
const glass = ['black','white','red']
// Width, height and approximate visible display width in mm, finishes, front design.
const models = {
    iphone5s: [58.6,123.8,49.9,metal,'chamfer'],
    ipodtouch6: [58.6,123.4,49.9,['black','silver'],'touch'],
    iphone6: [67,138.1,58.5,metal,'rounded'],
    iphone6plus: [77.8,158.1,68.4,metal,'rounded'],
    iphone8: [67.3,138.4,58.5,[...glass,'gold'],'glass'],
    iphone8plus: [78.1,158.4,68.4,[...glass,'gold'],'glass'],
    iphonese2: [67.3,138.4,58.5,glass,'se'],
    iphonexs: [70.9,143.6,62.2,metal,'notch'],
    iphonexsmax: [77.4,157.5,68.9,metal,'notch'],
    iphone14pro: [71.5,147.5,65,['black'],'island'],
    iphone14promax: [77.6,160.7,71.2,['black'],'island'],
    ipadair: [169.5,240,147.8,['black','white'],'classic'],
    ipadair2: [169.5,240,147.8,metal,'tablet'],
    ipadair3: [174.1,250.6,160,metal,'tablet'],
    ipadmini2: [134.7,200,120.4,['black','white'],'classic'],
    ipadmini3: [134.7,200,120.4,metal,'tablet'],
    ipadmini4: [134.8,203.2,120.4,metal,'tablet'],
    ipadmini5: [134.8,203.2,120.4,metal,'tablet']
}

function render(model, finish, [w,h,sw,,style]) {
    const tablet = model.startsWith('ipad')
    const touch = style === 'touch'
    const square = touch || style === 'classic'
    const top = style === 'chamfer' || touch || tablet
    const notch = style === 'notch'
    const island = style === 'island'
    const full = notch || island
    const light = !full && style !== 'se' && ['white','silver','gold'].includes(finish)
    const [shade,shine] = finishes[finish]
    const cx = w/2, r = island ? 12 : full ? 10.8 : tablet ? 10 : top ? 7.6 : 9.7
    const x = (w-sw)/2, y = full ? x : (h-sw*(tablet ? 4/3 : 16/9))/2
    let body = ''
    function rect(x,y,w,h,r,fill) {
        body += `<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="${r}" fill="${fill}"/>`
    }
    function circle(x,y,r,fill) {
        body += `<circle cx="${x}" cy="${y}" r="${r}" fill="${fill}"/>`
    }
    function lens(x,y,r) {
        circle(x,y,r,'#343541')
        circle(x,y,r*.84,'#070814')
        circle(x,y,r*.54,'#243055')
        circle(x-r*.17,y-r*.21,r*.2,'#626984')
    }
    const edge = 'url(#edge)'
    if (top) rect(w-20,-.68,10,2,.6,edge)
    else rect(w-1,h*.202,1.8,full ? 17 : 10,.6,edge)
    const keyX = tablet ? w-1 : -.8
    if (!touch && (!tablet || style === 'classic' || model==='ipadmini3'))
        rect(keyX,h*.125,1.8,5.6,.6,edge)
    const keyY = tablet ? 22 : h*.206
    for (const shift of [0,top && !tablet ? 10 : 14])
        rect(keyX,keyY+shift,1.8,style==='chamfer' ? 5 : 10,.65,edge)
    rect(0,0,w,h,r,shade)
    rect(.15,.15,w-.3,h-.3,r-.15,edge)
    const rim = tablet ? 1 : style==='chamfer' ? .86 : 1.15
    rect(rim,rim,w-2*rim,h-2*rim,r-rim,'#08090c')
    rect(rim+.22,rim+.22,w-2*rim-.44,h-2*rim-.44,r-rim-.22,light ? '#f5f4f1' : '#0a0b0e')
    const radius = full ? r-x : .36
    rect(x-.25,y-.25,sw+.5,h-2*y+.5,radius+.25,'#06070a')
    rect(x,y,sw,h-2*y,radius,'url(#glass)')
    if (notch) {
        const a=cx-17.5, b=cx+17.5
        body += `<path fill="#0a0b0e" d="M${a-2} ${y-.5} Q${a} ${y} ${a} ${y+2} Q${a} ${y+5.8} ${a+4} ${y+5.8} H${b-4} Q${b} ${y+5.8} ${b} ${y+2} Q${b} ${y} ${b+2} ${y-.5}Z"/>`
        rect(cx-5,y+1.6,10,1.2,.6,'#303039')
        lens(cx+8,y+2.2,1.33)
    } else if (island) {
        rect(cx-10.5,y+2.1,21,6,3,'#020206')
        lens(cx+7,y+5.1,1.65)
    } else {
        const center = tablet || top
        lens(center ? cx : cx-10,center && !tablet && !touch ? y*.3 : y*.51,model==='ipadmini5' ? 1.68 : 1.34)
        if (!tablet && !touch) {
            const len = style==='glass' || style==='se' ? 12 : 9.6
            rect(cx-len/2,y*(top?.63:.51)-.65,len,1.3,.65,light ? '#34343a' : '#2c2d33')
            if (!top) rect(cx-2,y*.28,4,1.2,.6,light ? '#28282d' : '#17171b')
        }
        const cy = h-y/2
        circle(cx,cy,5.68,square ? '#53565d' : edge)
        circle(cx,cy,5.14,light ? '#f6f5f1' : '#101115')
        if (square) {
            rect(cx-2.45,cy-2.45,4.9,4.9,1.15,'#949598')
            rect(cx-2,cy-2,4,4,.85,light ? '#f6f5f1' : '#101115')
        }
    }
    return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="-1 -1 ${w+2} ${h+2}">
    <defs>
      <linearGradient id="edge" x2="22%" y2="100%">
       <stop stop-color="${shade}"/><stop offset=".08" stop-color="${shine}"/>
       <stop offset=".25" stop-color="${shade}"/><stop offset=".62" stop-color="${shine}"/>
       <stop offset=".89" stop-color="${shade}"/><stop offset="1" stop-color="${shine}"/>
      </linearGradient>
      <linearGradient id="glass" x2="49%" y2="100%">
       <stop stop-color="#424754"/><stop offset=".31" stop-color="#292d38"/>
       <stop offset=".313" stop-color="#21242e"/><stop offset="1" stop-color="#10121a"/>
      </linearGradient>
    </defs>${body}</svg>`
}

const dir = mkdtempSync(tmpdir() + '/rustra1n-render-')
const input = dir + '/device.svg'
for (const [model,spec] of Object.entries(models)) {
    for (const finish of spec[3]) {
        const path = fileURLToPath(new URL(`../assets/devices/${model}_${finish}.png`,import.meta.url))
        writeFileSync(input, render(model, finish, spec))
        execFileSync('rsvg-convert', ['-h', '960', '-o', path, input], {stdio:'inherit'})
    }
}
rmSync(dir, {recursive:true})
