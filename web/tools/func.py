from playwright.sync_api import sync_playwright
with sync_playwright() as p:
    b=p.chromium.launch();pg=b.new_page(viewport={'width':390,'height':800});e=[];pg.on('pageerror',lambda x:e.append(str(x)))
    pg.goto('file:///home/claude/game/index.html');pg.wait_for_timeout(400);ev=pg.evaluate
    print('boss fail',ev("()=>{const T=window.__t;T.S.hz=5;T.S.zone=5;T.spawn();for(let i=0;i<320;i++)T.step(.1);return [T.S.zone,T.S.hz,T.S.auto,T.M.boss]}"))
    print('boss win',ev("()=>{const T=window.__t;T.S.auto=true;T.S.zone=5;T.S.lv[0]=150;T.calc();T.spawn();for(let i=0;i<40;i++)T.step(.1);return [T.S.zone,T.S.hz]}"))
    print('kills',ev("()=>{const T=window.__t;const a=T.S.hz;for(let i=0;i<400;i++)T.step(.1);return [a,T.S.hz,T.S.zone]}"))
    print('coins',ev("()=>{const T=window.__t;const g=T.S.gold;T.M.hp=1;T.click();return [document.querySelectorAll('.coin').length]}")); pg.wait_for_timeout(2500); print('coins after', ev("()=>document.querySelectorAll('.coin').length"))
    print('skill',ev("()=>{const T=window.__t;T.S.up[0]|=4;T.calc();const a=T.C.dps;T.useSkill(0);const s=JSON.stringify(T.S.sk[0]);T.useSkill(0);return s}"))
    print('primal+souls',ev("()=>{const T=window.__t;const S=T.S;S.hz=100;S.zone=100;S.lv[0]=900;S.lv[3]=900;S.pz={100:true};T.calc();T.spawn();for(let i=0;i<50;i++)T.step(.1);return [S.hz,S.pend,T.pendingSouls(),S.gild.join('')]}"))
    pg.click('nav button[data-t=anc]');pg.click('#asc');pg.wait_for_timeout(200);pg.click('#yes');pg.wait_for_timeout(300)
    print('after ascend',ev("()=>{const S=window.__t.S;return [S.souls,S.zone,S.hz,S.lv[1],S.st.asc,S.gild.join('')]}"))
    pg.click('[data-anc=fervor]');print('anc',ev("()=>[window.__t.S.souls,window.__t.S.anc.fervor]"))
    ev("()=>dispatchEvent(new Event('pagehide'))");pg.reload();pg.wait_for_timeout(400);print('reload',ev("()=>[window.__t.S.souls,window.__t.S.anc.fervor,window.__t.S.st.asc]"))
    ev("()=>{const T=window.__t;T.S.pickT=0;T.step(.05)}");pg.wait_for_timeout(100);pg.dispatch_event('#pick','pointerdown');print('gift',pg.inner_text('#toast'))
    print('zone click',ev("()=>{const T=window.__t;T.S.hz=20;return 1}"));pg.wait_for_timeout(300);pg.click('.zt[data-z=\"3\"]',timeout=3000) if pg.query_selector('.zt[data-z=\"3\"]') else None;print(ev("()=>window.__t.S.zone"))
    print('errors',e);b.close()
