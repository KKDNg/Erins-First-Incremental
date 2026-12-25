const TYPES={ // beats = the two types this one is strong against
  moss:{n:'Moss',beats:['tide','stone'],c:'#3fa34d',sky:'#c8ec8b',h:['#9bd46a','#6cb84f','#4b9a43']},
  ember:{n:'Ember',beats:['moss','gloom'],c:'#e8512f',sky:'#ffbd8a',h:['#ff9363','#ee6a48','#cf4a38']},
  tide:{n:'Tide',beats:['ember','stone'],c:'#1685b8',sky:'#a5e6ee',h:['#6fcfe0','#3fb0cf','#2790b5']},
  spark:{n:'Spark',beats:['tide','gloom'],c:'#e0a400',sky:'#ffe680',h:['#ffd147','#f5b52b','#dd9518']},
  stone:{n:'Stone',beats:['ember','spark'],c:'#8a7f95',sky:'#e3d9f2',h:['#c4b5da','#a493c0','#8573a3']},
  gloom:{n:'Gloom',beats:['moss','spark'],c:'#5c43a8',sky:'#c3b2f0',h:['#9f88dd','#7c64c2','#5f49a3']}};
// name, type, body, main colour, accent colour, size, eyes, mouth, extras
const BEASTS=[
['Dobble','stone','pebble','#b9aebf','#6d5f7d',.7,'dot','smile','feet spots'],
['Dobbler','stone','pebble','#a398b0','#ffb45e',.85,'dot','flat','feet cracks tuft'],
['Dobbolith','stone','boulder','#8d819c','#ffb45e',1,'cross','teeth','feet cracks arms'],
['Fizzwick','spark','tall','#ffd447','#e2552b',.7,'wide','o','feet wick'],
['Fizzbang','spark','tall','#ffc02e','#d62f6d',.95,'wide','grin','feet wick stripes arms'],
['Puddlum','tide','drop','#6fd0ea','#ffffff',.65,'dot','smile','puddle'],
['Puddlump','tide','cloud','#4fb9e0','#ffffff',.85,'sleepy','smile','puddle bubbles'],
['Puddlemont','tide','cloud','#2f9ccc','#c9f4ff',1,'cross','flat','puddle bubbles fins'],
['Sootsy','ember','drop','#57414f','#ff7a3c',.7,'wide','o','feet glow'],
['Cindersnoot','ember','pear','#6b4350','#ff6a2e',.95,'cross','snoot','feet glow tail'],
['Tuffet','moss','cloud','#7cc95a','#f7e36a',.7,'dot','smile','feet flower'],
['Tufftuff','moss','cloud','#5eb34d','#ff8fb0',.88,'sleepy','grin','feet flower spots'],
['Thicketuff','moss','cloud','#3f9548','#ffd447',1,'cross','teeth','feet flower antlers'],
['Dimble','gloom','pebble','#8b74d1','#ffe680',.72,'one','smile','feet'],
['Dimbleshade','gloom','pear','#6b52b8','#ffe680',.95,'one','teeth','feet horns'],
['Snorkle','tide','tall','#5fc7c0','#ff8a5e',.78,'dot','snoot','feet fins'],
['Snorkelope','tide','pear','#3aa9ab','#ff8a5e',1,'sleepy','snoot','feet fins antlers'],
['Zizz','spark','drop','#ffe05c','#4a3b8f',.66,'dot','o','wings stripes'],
['Zizzazz','spark','pebble','#ffcf2e','#4a3b8f',.9,'cross','grin','wings stripes antennae'],
['Gravelda','stone','boulder','#b59bb0','#4fc3b0',1,'sleepy','smile','feet crystals arms'],
['Lanternook','gloom','slab','#5a4a94','#ffcf4a',.85,'dot','smile','feet lantern'],
['Toastle','ember','slab','#e9a15c','#a4542a',.76,'dot','smile','feet crust'],
['Toastlebrute','ember','slab','#d9823f','#7d3420',1,'cross','teeth','feet crust arms glow'],
['Fernanda','moss','pear','#8fcf6a','#2f7d46',.85,'sleepy','smile','feet fronds'],
['Brambleton','moss','boulder','#5a9a58','#d13f7a',1,'cross','grin','feet spikes flower'],
['Voltato','spark','pear','#d9a95c','#ffe24a',.8,'dot','flat','feet spots bolt'],
['Voltatogre','spark','boulder','#c08a3e','#ffe24a',1,'cross','teeth','feet bolt arms spots'],
['Hushling','gloom','drop','#a99be0','#ffffff',.7,'sleepy','o','puddle antennae'],
['Hushowler','gloom','tall','#7463bd','#ffffff',.98,'wide','o','feet wings horns'],
['Mount Grumble','stone','boulder','#7b7088','#ffffff',1.08,'cross','flat','feet snow arms cracks']];

let uid=0;
const BODY={pebble:['M26 132C26 82 58 56 100 56S174 82 174 132 150 178 100 178 26 172 26 132Z',110,26],pear:['M60 82C60 46 78 32 100 32S140 46 140 82C152 102 166 120 166 144 166 168 140 178 100 178S34 168 34 144C34 120 48 102 60 82Z',82,20],tall:['M56 92C56 42 74 22 100 22S144 42 144 92V150C144 170 128 178 100 178S56 170 56 150Z',80,20],boulder:['M30 156Q26 148 32 134L46 92Q48 84 56 80L82 60Q90 56 98 56L128 58Q136 60 140 66L164 96Q168 102 169 110L175 148Q176 178 156 178H48Q34 178 30 156Z',110,27],drop:['M100 18C110 52 162 88 162 134 162 164 134 178 100 178S38 164 38 134C38 88 90 52 100 18Z',116,22],cloud:['M52 178C22 178 14 146 36 134 20 108 48 84 68 94 74 60 118 54 130 86 160 78 180 106 162 130 188 144 178 178 148 178Z',124,24],slab:['M44 62Q44 42 64 42H136Q156 42 156 62V158Q156 178 136 178H64Q44 178 44 158Z',98,24]};
const TOP={pebble:56,pear:32,tall:22,boulder:57,drop:22,cloud:66,slab:42};
function beast(i,shiny){
  const [,,body,m0,a0,size,eyes,mouth,ex]=BEASTS[i],m=shiny?a0:m0,a=shiny?m0:a0,x=ex.split(' '),h=k=>x.includes(k),[d,ey,gap]=BODY[body],id='c'+(++uid),t=TOP[body],k='#22133c';
  let back='',on='',front='';
  if(h('feet'))back+=`<ellipse cx="70" cy="180" rx="20" ry="11" fill="${k}"/><ellipse cx="130" cy="180" rx="20" ry="11" fill="${k}"/>`;
  if(h('puddle'))back+=`<ellipse cx="100" cy="180" rx="88" ry="12" fill="${m}" opacity=".55"/>`;
  if(h('tail'))back+=`<path d="M150 150C196 150 196 104 176 90" fill="none" stroke="${m}" stroke-width="16" stroke-linecap="round"/><circle cx="176" cy="88" r="13" fill="${a}"/>`;
  if(h('wings'))back+=`<ellipse cx="30" cy="92" rx="34" ry="19" transform="rotate(28 30 92)" fill="#fff" opacity=".85"/><ellipse cx="170" cy="92" rx="34" ry="19" transform="rotate(-28 170 92)" fill="#fff" opacity=".85"/>`;
  if(h('fins'))back+=`<path d="M48 110L8 92 20 132 8 156 48 146ZM152 110L192 92 180 132 192 156 152 146Z" fill="${a}"/>`;
  if(h('arms'))back+=`<path d="M40 118Q8 122 14 152M160 118Q192 122 186 152" fill="none" stroke="${m}" stroke-width="20" stroke-linecap="round"/>`;
  if(h('antlers'))back+=`<path d="M72 ${t+14}C56 ${t-14} 50 ${t-20} 44 ${t-34}M58 ${t-10}L34 ${t-8}M128 ${t+14}C144 ${t-14} 150 ${t-20} 156 ${t-34}M142 ${t-10}L166 ${t-8}" fill="none" stroke="${a==='#ffffff'?k:a}" stroke-width="9" stroke-linecap="round"/>`;
  if(h('horns'))back+=`<path d="M68 ${t+22}Q44 ${t} 50 ${t-26}Q72 ${t-14} 90 ${t+10}ZM132 ${t+22}Q156 ${t} 150 ${t-26}Q128 ${t-14} 110 ${t+10}Z" fill="${a}"/>`;
  if(h('antennae'))back+=`<path d="M84 ${t+10}Q74 ${t-20} 56 ${t-26}M116 ${t+10}Q126 ${t-20} 144 ${t-26}" fill="none" stroke="${k}" stroke-width="5"/><circle cx="54" cy="${t-27}" r="9" fill="${a}"/><circle cx="146" cy="${t-27}" r="9" fill="${a}"/>`;
  if(h('spikes'))back+=`<path d="M40 110L10 96 34 84 22 56 54 70 58 36 82 60 100 26 118 60 146 38 146 70 178 60 166 88 190 104 160 112Z" fill="${a}"/>`;
  if(h('crystals'))back+=`<path d="M58 84L46 40 70 24 84 66ZM88 64L92 14 114 14 116 64ZM122 66L142 30 160 48 146 86Z" fill="${a}"/><path d="M58 84L70 24 84 66ZM100 64L114 14 116 64Z" fill="#fff" opacity=".35"/>`;
  if(h('fronds'))back+=`<path d="M100 ${t+12}C80 ${t-30} 44 ${t-26} 30 ${t+2} 62 ${t-8} 82 ${t} 100 ${t+12}ZM100 ${t+12}C120 ${t-30} 156 ${t-26} 170 ${t+2} 138 ${t-8} 118 ${t} 100 ${t+12}ZM100 ${t+14}C84 ${t-20} 92 ${t-42} 106 ${t-46} 116 ${t-20} 112 ${t} 100 ${t+14}Z" fill="${a}"/>`;
  if(h('glow'))front+=`<path d="M100 ${t+14}C72 ${t+2} 78 ${t-22} 92 ${t-40} 92 ${t-22} 104 ${t-26} 106 ${t-44} 128 ${t-22} 130 ${t+2} 100 ${t+14}Z" fill="${a}"/><path d="M101 ${t+12}C88 ${t+2} 92 ${t-10} 101 ${t-20} 112 ${t-8} 112 ${t+2} 101 ${t+12}Z" fill="#ffe680"/>`;
  if(h('wick'))front+=`<path d="M100 ${t+4}Q98 ${t-16} 114 ${t-22}" fill="none" stroke="${k}" stroke-width="6" stroke-linecap="round"/><path d="M118 ${t-42}l4 12 12-2-8 9 8 9-12-1-4 12-5-11-12 2 8-10-8-8 12 1Z" fill="${a}"/>`;
  if(h('tuft'))front+=`<path d="M82 ${t+6}Q76 ${t-16} 66 ${t-20} 86 ${t-24} 94 ${t-10} 96 ${t-32} 112 ${t-34} 106 ${t-18} 112 ${t-8} 124 ${t-18} 134 ${t-12} 120 ${t-4} 118 ${t+6}Z" fill="${a}"/>`;
  if(h('flower'))front+=[0,72,144,216,288].map(r=>`<ellipse cx="128" cy="${t+4}" rx="9" ry="14" transform="rotate(${r} 128 ${t+16})" fill="${a}"/>`).join('')+`<circle cx="128" cy="${t+16}" r="8" fill="#fff"/>`;
  if(h('bolt'))front+=`<path d="M108 ${t-38}L80 ${t} 98 ${t} 90 ${t+24} 122 ${t-12} 102 ${t-12}Z" fill="${a}" stroke="${k}" stroke-width="3" stroke-linejoin="round"/>`;
  if(h('spots'))on+=`<circle cx="52" cy="146" r="12" fill="${a}" opacity=".45"/><circle cx="148" cy="136" r="9" fill="${a}" opacity=".45"/><circle cx="134" cy="160" r="13" fill="${a}" opacity=".45"/><circle cx="76" cy="${t+16}" r="8" fill="${a}" opacity=".45"/>`;
  if(h('stripes'))on+=`<path d="M20 144H180M20 168H180" stroke="${a}" stroke-width="12" opacity=".75"/>`;
  if(h('cracks'))on+=`<path d="M46 96L64 112 56 128 70 144M150 118L138 134 148 148 138 168" fill="none" stroke="${k}" stroke-width="4" opacity=".5"/>`;
  if(h('crust'))on+=`<path d="${d}" fill="none" stroke="${a}" stroke-width="22"/>`;
  if(h('snow'))on+=`<path d="M20 40H180V92L158 104 140 90 120 108 100 92 80 108 62 92 44 106 20 96Z" fill="${a}"/>`;
  if(h('bubbles'))front+=`<circle cx="30" cy="70" r="9" fill="${a}" opacity=".7"/><circle cx="172" cy="56" r="13" fill="${a}" opacity=".6"/><circle cx="154" cy="28" r="7" fill="${a}" opacity=".7"/>`;
  if(h('lantern'))front+=`<path d="M100 42V18H152V34" fill="none" stroke="${k}" stroke-width="6" stroke-linejoin="round"/><rect x="138" y="34" width="28" height="34" rx="8" fill="${a}" stroke="${k}" stroke-width="5"/>`;
  const L=100-gap,R=100+gap;let f='';
  const eye=(cx,r)=>`<circle cx="${cx}" cy="${ey}" r="${r}" fill="#fff"/><circle cx="${cx+(cx<100?2:-2)}" cy="${ey+2}" r="${r*.55}" fill="${k}"/><circle cx="${cx-2}" cy="${ey-2}" r="${r*.2}" fill="#fff"/>`;
  if(eyes==='dot')f=`<circle cx="${L}" cy="${ey}" r="8" fill="${k}"/><circle cx="${R}" cy="${ey}" r="8" fill="${k}"/><circle cx="${L-2}" cy="${ey-3}" r="2.6" fill="#fff"/><circle cx="${R-2}" cy="${ey-3}" r="2.6" fill="#fff"/>`;
  if(eyes==='wide')f=eye(L,15)+eye(R,15);
  if(eyes==='one')f=eye(100,24);
  if(eyes==='sleepy')f=eye(L,13)+eye(R,13)+`<path d="M${L-14} ${ey-1}a14 14 0 0 1 28 0ZM${R-14} ${ey-1}a14 14 0 0 1 28 0Z" fill="${m}" stroke="${k}" stroke-width="3"/>`;
  if(eyes==='cross')f=eye(L,13)+eye(R,13)+`<path d="M${L-16} ${ey-20}L${L+14} ${ey-9}M${R+16} ${ey-20}L${R-14} ${ey-9}" stroke="${k}" stroke-width="7" stroke-linecap="round"/>`;
  const my=ey+(eyes==='one'?36:24);
  f+={smile:`<path d="M88 ${my}Q100 ${my+12} 112 ${my}" fill="none" stroke="${k}" stroke-width="5" stroke-linecap="round"/>`,flat:`<path d="M86 ${my+4}H114" stroke="${k}" stroke-width="5" stroke-linecap="round"/>`,o:`<ellipse cx="100" cy="${my+5}" rx="7" ry="9" fill="${k}"/>`,grin:`<path d="M80 ${my-2}H120Q118 ${my+20} 100 ${my+20}T80 ${my-2}Z" fill="${k}"/><path d="M88 ${my+13}Q100 ${my+6} 112 ${my+13} 108 ${my+19} 100 ${my+19}T88 ${my+13}Z" fill="#ff6d8c"/>`,teeth:`<path d="M76 ${my}H124V${my+16}H76Z" fill="${k}" stroke="${k}" stroke-width="5" stroke-linejoin="round"/><path d="M80 ${my}l6 11 6-11ZM96 ${my}l6 11 6-11ZM112 ${my}l5 11 6-11Z" fill="#fff"/>`,snoot:`<ellipse cx="100" cy="${my+4}" rx="22" ry="15" fill="${a}"/><circle cx="92" cy="${my+3}" r="4" fill="${k}"/><circle cx="108" cy="${my+3}" r="4" fill="${k}"/>`}[mouth];
  if(shiny)front+=[[24,60,1],[176,96,.8],[150,22,1.1],[40,24,.7]].map(([X,Y,s])=>`<path transform="translate(${X} ${Y}) scale(${s})" d="M0-16Q2-2 16 0 2 2 0 16-2 2-16 0-2-2 0-16Z" fill="#fff" stroke="${k}" stroke-width="2"/>`).join('');
  return `<svg class="b" viewBox="0 0 200 200" aria-hidden="true"><clipPath id="${id}"><path d="${d}"/></clipPath><ellipse cx="100" cy="184" rx="${74*size}" ry="9" fill="${k}" opacity=".22"/><g transform="translate(100 186) scale(${size}) translate(-100 -186)">${back}<path d="${d}" fill="${m}"/><g clip-path="url(#${id})">${on}<path d="M200 0V200H0C120 196 172 150 168 60Z" fill="${k}" opacity=".13"/><ellipse cx="66" cy="${t+20}" rx="26" ry="13" transform="rotate(-32 66 ${t+20})" fill="#fff" opacity=".35"/></g>${f}${front}</g></svg>`}
const ICON={moss:'M12 21C3 15 4 6 19 4 21 16 14 19 9 17M8 19L15 9',ember:'M12 3C14 8 19 10 18 16A6 6 0 0 1 6 16C6 12 9 12 9 8 11 9 12 6 12 3Z',tide:'M12 3C15 8 19 11 19 15A7 7 0 0 1 5 15C5 11 9 8 12 3Z',spark:'M14 2L5 14H11L9 22 19 9H13Z',stone:'M4 17L7 8 13 5 19 9 21 17 17 20H7Z',gloom:'M15 3A9.500 9.500 0 1 0 21 16 8 8 0 0 1 15 3Z'};
const ty=t=>`<svg class="ty" viewBox="-2 -2 28 28" role="img" aria-label="${TYPES[t].n}"><circle cx="12" cy="12" r="13.500" fill="${TYPES[t].c}" stroke="#fff" stroke-width="1.500"/><g transform="translate(3.500 3.500) scale(.7)"><path d="${ICON[t]}" fill="#fff"/></g></svg>`;
const SK=['#f3c19b','#8a5a3c','#d99a6c','#6b4330','#f0c9a4','#b57a50','#c98a5e','#f5d0b5','#9c6644','#e2ad84','#f0c6a8','#7a4b34'];
const LOOK=[ // things drawn over a plain face, 64 x 64
'<path d="M12 28C10 10 54 6 52 28L44 20 36 26 28 18 20 26Z" fill="#7a3b1d"/><path d="M27 47h10" stroke="#fff" stroke-width="4"/>',
'<circle cx="32" cy="10" r="9" fill="#d9d4e0"/><path d="M11 32C9 10 55 10 53 32 46 18 18 18 11 32Z" fill="#d9d4e0"/><circle cx="24" cy="32" r="6" fill="none" stroke="#22133c" stroke-width="2"/><circle cx="40" cy="32" r="6" fill="none" stroke="#22133c" stroke-width="2"/>',
'<path d="M4 24Q32 12 60 24 54 28 48 26 46 6 32 6S18 6 16 26Q8 28 4 24Z" fill="#2f7d8c"/><path d="M18 40Q32 60 46 40 40 46 32 44 24 46 18 40Z" fill="#6b6375"/>',
'<path d="M12 30C8 8 56 8 52 30 50 20 14 20 12 30Z" fill="#22133c"/><path d="M50 14Q64 18 60 34 54 28 48 22Z" fill="#22133c"/><path d="M12 23Q32 16 52 23" stroke="#ffd447" stroke-width="5" fill="none"/>',
'<path d="M16 22C4 18 10 2 22 6 28-2 40-2 44 6 56 2 60 18 48 22V26H16Z" fill="#fff"/><path d="M24 41Q32 37 40 41" stroke="#22133c" stroke-width="3" fill="none"/>',
'<path d="M14 24Q32 2 50 24Z" fill="#d81e4f"/><path d="M20 30L28 33M44 30L36 33" stroke="#22133c" stroke-width="3"/><path d="M20 44Q32 54 44 44L42 52H22Z" fill="#22133c"/>',
'<path d="M11 32C8 8 32 10 32 22Z" fill="#e8512f"/><path d="M53 32C56 8 32 10 32 22Z" fill="#1685b8"/><circle cx="10" cy="24" r="8" fill="#e8512f"/><circle cx="54" cy="24" r="8" fill="#1685b8"/>',
'<path d="M10 40C4 6 60 6 54 40 54 24 46 18 32 18S10 24 10 40Z" fill="#a33b2a"/><path d="M12 22H52L48 14H16Z" fill="#3fa34d"/>',
'<path d="M12 28C10 6 54 6 52 28Z" fill="#e8512f"/><path d="M14 27H50V35Q41 40 32 34 23 40 14 35Z" fill="#22133c"/><path d="M19 30h7M38 30h7" stroke="#8fe3ff" stroke-width="3"/>',
'<path d="M8 22H56L48 16Q46 4 32 4T16 16Z" fill="#3b2c78"/><circle cx="32" cy="13" r="4" fill="#ffd447"/><path d="M20 30h8M36 30h8" stroke="#22133c" stroke-width="3"/>',
'<path d="M18 20Q32 0 46 20Z" fill="#7a5a34"/><path d="M6 22Q32 16 58 22 32 28 6 22Z" fill="#93703f"/><circle cx="40" cy="32" r="8" fill="#ffffff66" stroke="#22133c" stroke-width="3"/>',
'<path d="M10 44C6 12 58 12 54 44 58 56 48 58 47 40V26H17V40C16 58 6 56 10 44Z" fill="#22133c"/><path d="M16 20L18 6 26 14 32 3 38 14 46 6 48 20Z" fill="#ffd447"/>'];
