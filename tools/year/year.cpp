// Planning model for the one-year journey: a quick stand-in for the bot, which is too slow for a year of play.
// It guesses farming income instead of playing every hit, so trust it for the shape of the plan, not exact times.
//   g++ -O3 -o year year.cpp
//   ./year GENS=1 ADD=0 SUP=0.05            finds one HP growth per generation so each ends on its target day
//   cp gens.csv curve.csv; ./year ADD=0 SUP=0.05 EVERY=7200   the same year for someone who looks every 2 hours
// SUP: whole-team bonus of a non-attack move. KEEPP=0: evolving takes the new Pokemon's price (breaks the balance).
// data.txt is made by prep.py from the PokeAPI CSV files: type chart, then type 1, type 2, evolves from,
// best attack stat, and moves (level x10, id, power or 0) for each Pokemon.
#include <bits/stdc++.h>
using namespace std; typedef long double F;
double SUP=0.10, ATK=50, DP=0.8; bool ADD=true; bool KEEPP=true; 
double chart_[15][15]; struct Mon{int t1,t2,ev; double atk; vector<array<int,3>> mv;}; vector<Mon> M; int N=1025;
static float EFF[1026][1025];
vector<F> HP10; F pw107[200000], pw2[20000];
F hpz(int z){ int n=(z-1)/10, j=z-10*n; if(n==0) return ceill(10*(z-1+powl(1.55L,z-1))); return HP10[n]*powl(HP10[n+1]/HP10[n],j/10.0L); }
struct O{F c,dw,a;int l,mv;};
struct H{int num,lvl; F c0,dmg,own,w; bool dual; vector<int> known; int no; O o[5];};
F geo(F c0,int l,int n){ return c0*(pw107[l+n]-pw107[l])/0.07L; }
F lm(int l){ return l*pw2[l/14]; }
struct S{ vector<H> h; F gold=0, all=1; double t=0; long buys=0; };
void refresh(H&x){
  x.w=x.dmg*lm(x.lvl)*x.own; x.no=0; F b=x.dmg*x.own;
  auto add=[&](int l,int k){ F c=geo(x.c0,x.lvl,l-x.lvl),m=b*lm(l),a=1; if(k>=0){auto&v=M[x.num-1].mv[k]; c+=x.c0*pw107[v[0]]*10; if(v[2]>0)m*=1+v[2]/ATK; else a=1+SUP;} x.o[x.no++]={c,m-x.w,a,l,k}; };
  if(!x.lvl) add(1,-1);
  add((x.lvl/14+1)*14,-1); if(x.lvl) add(x.lvl+1,-1);
  if(x.num){int c=0; auto&mv=M[x.num-1].mv; for(int k=0;k<(int)mv.size()&&c<2;k++) if(find(x.known.begin(),x.known.end(),mv[k][1])==x.known.end()){add(max(x.lvl,mv[k][0]),k);c++;}}
}
void rebase(H&x){ if(!x.num){x.c0=5;x.dmg=1;x.dual=false;return;} x.c0=ceill(5*hpz(x.num*10)/10); x.dmg=ceill(M[x.num-1].atk/84*0.6L*powl(x.c0,(F)DP)); x.dual=M[x.num-1].t2>=0; }
// dps against creature sp (0-based): plain, and with every type skill on
void dps(const S&s,int sp,F&p,F&k){ F a=0,b=0; for(auto&x:s.h){F v=x.w*(x.num?EFF[x.num][sp]:1); a+=v; b+=v*(x.num?(x.dual?4:2):1);} p=roundl(1+a*s.all); k=roundl(1+b*s.all); }
double killt(F hp,F d){ F h=ceill(hp/d); if(h<1)h=1; return (double)(h-1)+0.6; }
F rate(const S&s,int top){ F best=0; int lo=max(1,top-40); F p=0,k=0; int last=-1; for(int z=top;z>=lo;z--){ if(z%10==0) continue; int sp=(z-1)/10; if(sp!=last){dps(s,sp,p,k);last=sp;} F hp=hpz(z); F g=ceill(hp/10); F r=0.9L*g/killt(hp,p)+0.1L*g/killt(hp,k); if(r>best)best=r; } return best; }
// buy the best offers for fighting creature n; returns the price of the offer it is saving for
F shop(S&s,int sp){ int sp2=min(sp+1,N-1);
  static vector<F> W; W.resize(s.h.size()); F tot=0;
  auto wt=[&](H&x){ return x.num? (0.7L*EFF[x.num][sp]+0.3L*EFF[x.num][sp2])*(x.dual?4:2):1.0L; };
  for(size_t i=0;i<s.h.size();i++){W[i]=wt(s.h[i]); tot+=s.h[i].w*W[i];}
  tot+=1/s.all;
  for(int it=0;it<200000;it++){
    F bv=-1; int bi=-1,bo=-1; F av=-1; int ai=-1,ao=-1;
    for(size_t i=0;i<s.h.size();i++){ H&x=s.h[i]; for(int j=0;j<x.no;j++){ O&o=x.o[j]; F r=(1+o.dw*W[i]/tot)*(o.a>1&&ADD? (s.all+SUP)/s.all : o.a); F v=(r<1.5?(r-1):logl(r)+0.0945L)/o.c; if(v>bv){bv=v;bi=i;bo=j;} if(o.c<=s.gold&&v>av){av=v;ai=i;ao=j;} } }
    if(bi<0) return 1e30L;
    F bc=s.h[bi].o[bo].c;
    // buy a worse affordable offer only if it barely delays the best one
    int i=bi,j=bo; if(bc>s.gold){ if(ai<0||av*(bc-s.gold)<=1.0L) return bc; i=ai;j=ao; }
    H&x=s.h[i]; O o=x.o[j]; s.gold-=o.c; x.lvl=o.l; if(o.mv>=0){auto&v=M[x.num-1].mv[o.mv]; x.known.push_back(v[1]); if(v[2]>0)x.own*=1+v[2]/ATK; else if(ADD) s.all+=SUP; else s.all*=1+SUP;}
    tot-=x.w*W[i]; refresh(x); tot+=x.w*W[i]; s.buys++;
  } return 1e30L; }
void recruit(S&s,int n){ int e=M[n-1].ev; for(auto&x:s.h) if(e&&x.num==e){F c=x.c0;x.num=n;rebase(x);if(KEEPP){x.c0=c;x.dmg=ceill(M[n-1].atk/84*0.6L*powl(c,(F)DP));}refresh(x);return;} H x; x.num=n;x.lvl=0;x.own=1;rebase(x);refresh(x);s.h.push_back(x); }
// play creature n (10 zones). false if it takes longer than limit
bool play(S&s,int n,double limit){ int sp=n-1; double t0=s.t; F p,k;
  for(int z=10*n-9;z<10*n;z++){ F hp=hpz(z),g=ceill(hp/10); shop(s,sp); dps(s,sp,p,k); double tt=killt(hp,p)*10; if(tt>600){ // too weak: farm first
        for(int q=0;q<100000&&killt(hp,p)*10>600;q++){ F need=shop(s,sp); F r=rate(s,max(1,z-1)); double dt=max(1.0,(double)min((F)limit,(need-s.gold)/r)); s.gold+=r*dt; s.t+=dt; shop(s,sp); dps(s,sp,p,k); if(s.t-t0>limit) return false; } tt=killt(hp,p)*10; }
      s.t+=tt; s.gold+=g*10; if(s.t-t0>limit) return false; }
  F hp=ceill(hpz(10*n)*10);
  for(int q=0;q<1000000;q++){ F need=shop(s,sp); dps(s,sp,p,k); if(k*30>=hp) break; F r=rate(s,10*n-1); double dt=max(1.0,(double)min((F)limit,(need-s.gold)/r)); s.gold+=r*dt; s.t+=dt; if(s.t-t0>limit) return false; }
  s.t+=killt(hp,k); s.gold+=ceill(hp/10); recruit(s,n); return s.t-t0<=limit; }
int GE[9]={151,251,386,493,649,721,809,905,1025};
int main(int c,char**v){ map<string,double> a; for(int i=1;i<c;i++){string q=v[i];auto e=q.find('=');a[q.substr(0,e)]=stod(q.substr(e+1));}
  auto G=[&](string k,double d){return a.count(k)?a[k]:d;}; SUP=G("SUP",SUP);ATK=G("ATK",ATK);DP=G("DP",DP);ADD=G("ADD",1);KEEPP=G("KEEPP",1); int top=G("N",1025); double SC=G("SC",1);
  pw107[0]=1;for(int i=1;i<200000;i++)pw107[i]=pw107[i-1]*1.07L; pw2[0]=1;for(int i=1;i<16000;i++)pw2[i]=pw2[i-1]*2;
  ifstream f("data.txt"); for(auto&r:chart_)for(double&x:r)f>>x; for(int i=0;i<N;i++){Mon m;int l;f>>m.t1>>m.t2>>m.ev>>m.atk>>l;m.mv.resize(l);for(auto&q:m.mv)f>>q[0]>>q[1]>>q[2];M.push_back(m);}
  auto ef=[&](int t,int s){double m=chart_[t][M[s].t1];if(M[s].t2>=0)m*=chart_[t][M[s].t2];return m==0?0.25:m;};
  for(int i=1;i<=N;i++)for(int s=0;s<N;s++){double e=ef(M[i-1].t1,s);if(M[i-1].t2>=0)e=max(e,ef(M[i-1].t2,s));EFF[i][s]=e;}
  HP10.assign(N+2,0); HP10[0]=1; HP10[1]=10*(9+powl(1.55L,9));
  S s; H tr;tr.num=0;tr.lvl=0;tr.own=1;rebase(tr);refresh(tr);s.h.push_back(tr);
  bool solve=G("SOLVE",1); double A=G("A",0),B=G("B",0),C=G("C",0);
  // one growth number per stretch; ends of stretches must land on their target day
  double YEAR=G("DAYS",365.25), PW=G("PW",2); vector<int> ends; { for(int e:{10,18,38,76,113,151,201,251,318,386,440,493,571,649,721,809,857,905,965,1025}) if(e<=top) ends.push_back(e); }
  if(G("GENS",0)){ ends.clear(); for(int e:{18,151,251,386,493,649,721,809,905,1025}) if(e<=top) ends.push_back(e); }
  auto goal=[&](int n){ return YEAR*86400*pow(n/1025.0,PW); };
  if(a.count("EVERY")){ double E=a["EVERY"]; { ifstream q("curve.csv"); string l; getline(q,l); while(getline(q,l)){ int n; double gr,lh; sscanf(l.c_str(),"%d,%lf,%lf",&n,&gr,&lh); HP10[n]=powl(10.0L,lh);} HP10[N+1]=HP10[N]; }
    int z=1; double t=0; int g=0; 
    while(z<=top*10&&t<86400.0*365*12){ // one look at the game
      int n=(z-1)/10+1; shop(s,n-1); double next=t+E; bool fresh=true; double tl=t;
      while(tl<next&&z<=top*10){ n=(z-1)/10+1; F p,k; dps(s,n-1,p,k); bool sk= tl-t<30; F hp=ceill(hpz(z)*(z%10?1:10)); F d=sk?k:p;
        if(z%10){ double tt=killt(hp,d)*10; double use=min(tt,next-tl); s.gold+=ceill(hp/10)*(F)(use/tt)*10; tl+=use; if(use<tt-1e-9) break; z++; }
        else if(d*30>=hp){ tl+=killt(hp,d); s.gold+=ceill(hp/10); recruit(s,n); z++; if(n==GE[g]){printf("gen %d day %.1f\n",g+1,tl/86400);fflush(stdout);g++;} }
        else { F r=rate(s,z-1); s.gold+=r*(next-tl); tl=next; } }
      t=next; } printf("looks every %.1fh: reached #%d day %.0f\n",E/3600,(z-1)/10,t/86400); return 0; }
  play(s,1,1e9); int from=2; ofstream o("gens.csv"); o<<"n,growth,log10hp,minutes,days,heroes,top_level\n"; clock_t t0=clock(); double prev=1.55;
  for(int e:ends){ double lim=goal(e); double lo=1.0,hi=1.6; S bs; double br=-1; vector<array<double,3>> bl;
    // bracket near the previous value first
    for(int it=0;it<G("IT",16);it++){ double mid= it==0? min(prev,1.3): (it==1&&br<0? 1+(prev-1)*0.6 : it==1? 1+(prev-1)*1.4 : (lo+hi)/2); F keep_=HP10[from-1]; vector<array<double,3>> log_; S q=s; bool ok=true; for(int n=from;n<=e;n++) HP10[n]=HP10[n-1]*powl(mid,10); for(int n=e+1;n<=min(N,e+1);n++) HP10[n]=HP10[n-1]*powl(mid,10);
      for(int n=from;n<=e&&ok;n++){ double b=q.t; ok=play(q,n,lim-q.t+1); int tl=0;for(auto&x:q.h)tl=max(tl,x.lvl); log_.push_back({(double)log10l(HP10[n]),(q.t-b)/60,(double)tl}); if(q.t>lim) ok=false; }
      if(ok){lo=mid;bs=move(q);br=mid;bl=log_;} else hi=mid; if(hi-lo<2e-5)break; }
    if(br<0){printf("no growth fits for %d-%d\n",from,e);return 0;}
    for(int n=from;n<=e+1&&n<=N;n++) HP10[n]=HP10[n-1]*powl(br,10);
    s=move(bs); prev=br; double tt=0; vector<double> ms; for(size_t i=0;i<bl.size();i++){ tt+=bl[i][1]; ms.push_back(bl[i][1]); o<<from+i<<','<<br<<','<<bl[i][0]<<','<<bl[i][1]<<','<<0<<','<<0<<','<<bl[i][2]<<"\n"; }
    sort(ms.begin(),ms.end()); o.flush();
    printf("#%d-%d growth %.4f | ends day %.2f (goal %.2f) | per Pokemon min %.0f median %.0f max %.0f minutes | log10HP %.0f top level %.0f heroes %zu buys %ld (%.0fs)\n",from,e,br,s.t/86400,lim/86400,ms[0],ms[ms.size()/2],ms.back(),(double)log10l(HP10[e]),bl.back()[2],s.h.size(),s.buys,double(clock()-t0)/CLOCKS_PER_SEC); fflush(stdout); from=e+1; }
}
