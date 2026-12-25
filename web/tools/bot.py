import json,sys
from playwright.sync_api import sync_playwright
BOT='''(H)=>{const T=window.__t;T.fast(true);T.S=T.fresh();T.spawn();let t=0;const mark={},hire={};let lastHz=1,lastT=0;
 while(t<H*3600){T.step(.1);t+=.1;T.click();
  for(let k=0;k<9;k++)if(T.skillOwned(k))T.useSkill(k);
  const S=T.S;
  for(let g=0;g<40;g++){let bought=false;
   for(let i=0;i<T.HEROES.length;i++)if(T.open(i))for(let k=0;k<7;k++){const u=T.UP[i][k];if(!(S.up[i]>>k&1)&&S.lv[i]>=u.l&&u.c<=S.gold*.9){T.buyUp(i,k);bought=true}}
   let best=-1,bv=0;const show=T.TY.length;
   for(let i=0;i<show;i++){if(!T.open(i))continue;const c=T.cost(i);if(c>S.gold)continue;const b=T.C.dps+T.C.click*10;S.lv[i]++;T.calc();const a=T.C.dps+T.C.click*10;S.lv[i]--;T.calc();const v=(a-b)/c;if(v>bv){bv=v;best=i}}
   if(best>=0){T.buy(best,'1');if(!hire[best])hire[best]=[S.hz,Math.round(t/60)];bought=true}
   if(!bought)break}
  if(T.S.hz>lastHz){lastHz=T.S.hz;lastT=t;if(lastHz%25==0)mark[lastHz]=Math.round(t/60)}
  if(!T.S.auto&&t-lastT>120)T.S.auto=true;
  if(t-lastT>1800)break}
 return {mark,hz:T.S.hz,min:Math.round(t/60),souls:T.pendingSouls(),hire,dps:T.C.dps}}'''
with sync_playwright() as p:
    b=p.chromium.launch();pg=b.new_page();e=[];pg.on('pageerror',lambda x:e.append(str(x)))
    pg.goto('file:///home/claude/game/index.html');pg.wait_for_timeout(400)
    print(json.dumps(pg.evaluate(BOT,float(sys.argv[1]) if len(sys.argv)>1 else 6)));print('errors',e);b.close()
