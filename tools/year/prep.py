import csv,json
D='/home/claude/dex/'
R=lambda f:list(csv.DictReader(open(D+f+'.csv')))
B='/home/claude/erins-first-incremental/data/'
dex=json.load(open(B+'dex.json'));ev=json.load(open(B+'evolves_from.json'));ch=json.load(open(B+'chart.json'))
get=(lambda i: ev[i-1]) if isinstance(ev,list) else (lambda i: ev.get(str(i),0))
mv={r['id']:r for r in R('moves')}
gen=lambda i: next(g for g,m in enumerate((151,251,386,493,649,721,809,905,1025),1) if i<=m)
pref={1:['1'],2:['3'],3:['5'],4:['8'],5:['11'],6:['15'],7:['17','18'],8:['20','25'],9:['25']}
raw={}
for r in R('pokemon_moves'):
    i=int(r['pokemon_id'])
    if i<=1025 and r['pokemon_move_method_id']=='1' and int(r['level'])>1:
        d=raw.setdefault((i,r['version_group_id']),{});m=int(r['move_id']);d[m]=min(int(r['level']),d.get(m,999))
S={}
for r in R('pokemon_stats'):
    i=int(r['pokemon_id'])
    if i<=1025:S.setdefault(i,{})[r['stat_id']]=int(r['base_stat'])
own={}
for i in range(1,1026):
    for v in pref[gen(i)]:
        if raw.get((i,v)): own[i]=raw[(i,v)];break
none=[]
with open('data.txt','w') as f:
    for row in ch: f.write(' '.join(map(str,row))+'\n')
    for i in range(1,1026):
        s=i
        while s and s not in own: s=get(s)
        L=sorted((l,m) for m,l in own.get(s,{}).items())
        if not L: none.append(dex[i-1][0])
        out=[]
        for l,m in L:
            dmg=mv[str(m)]['damage_class_id']!='1';p=mv[str(m)]['power']
            out+=[l*10,m,(p or '60') if dmg else 0]
        a=max(S[i]['2'],S[i]['4'])
        f.write(' '.join(map(str,[dex[i-1][1],dex[i-1][2],get(i),a,len(L)]+out))+'\n')
A=[max(S[i]['2'],S[i]['4']) for i in range(1,1026)]
print('no moves',len(none),none[:20],'avg attack',sum(A)/1025,'floor hours',10250*0, 1025*(91*0.6)/3600)
