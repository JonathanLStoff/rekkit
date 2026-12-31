"""Makes ThaumRust 3's particles, aura nodes, beams, stars and runes.

    py -3 mods/thaumrust_3/art/textures/effects/bake.py

Needs numpy and Pillow. Every shape is our own and comes from seeded noise and simulated
sparks, so a second run gives the same pictures.
"""
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

OUT = Path(__file__).resolve().parents[3] / "content/assets/thaumrust_3/textures"
TAU=2*np.pi
def lin(c): return np.power(np.clip(c,0,1),2.2)
def srgb(c): return np.power(np.clip(c,0,1),1/2.2)
def hx(h): return lin(np.array([int(h[i:i+2],16)/255 for i in(1,3,5)]))
def put(key,rgb,a,mode='RGBA'):
    """rgb as the screen shows it, a the alpha, both 0..1."""
    rgb=np.broadcast_to(rgb,a.shape+(3,)); q=np.rint(np.clip(np.dstack([rgb,a]),0,1)*255).astype(np.uint8); q[q[...,3]==0]=0
    im=Image.fromarray(q,'RGBA')
    if mode!='RGBA': im=im.convert('RGB')
    p=OUT/f'{key}.png'; p.parent.mkdir(parents=True,exist_ok=True); im.save(p,optimize=True)
def light(key,E,floor=.14,amax=1.,p=.5):
    """An additive glow of linear light E: the alpha stays above the shader's cut at 0.1 where there is light, the colour carries the last of the fade."""
    m=E.max(-1); E=E*(np.maximum(m-.003,0)/np.maximum(m,1e-9))[...,None]; m=E.max(-1); a=np.clip(np.maximum(m**p*amax,floor),0,1); a=np.where(m<=.00002,0,a); put(key,srgb(E/np.maximum(a,1e-6)[...,None]),a)
def grid(n,m=None):
    m=m or n; y,x=np.mgrid[:n,:m]; x=(x+.5)/m*2-1; y=(y+.5)/n*2-1; return x,y,np.hypot(x,y),np.arctan2(y,x)
def noise(shape,lo,beta=1.8,seed=0,hi=1e9):
    """Seamless noise, mean 0, spread 1: waves from lo cycles per tile up."""
    g=np.random.default_rng(seed); F=np.fft.fftn(g.normal(size=shape)); k=np.sqrt(sum(q**2 for q in np.meshgrid(*[np.fft.fftfreq(s)*s for s in shape],indexing='ij')))
    w=np.where((k>=lo)&(k<=hi),1/np.maximum(k,1)**beta,0); n=np.fft.ifftn(F*w).real; return (n-n.mean())/n.std()
def step(a,b,x): t=np.clip((x-a)/(b-a),0,1); return t*t*(3-2*t)
def sample(n,x,y):
    """Smooth seamless look-up, x and y in tiles."""
    h,w=n.shape; x=x*w-.5; y=y*h-.5; i=np.floor(x).astype(int); j=np.floor(y).astype(int); u=x-i; v=y-j
    q=lambda a,b:n[b%h,a%w]
    return (q(i,j)*(1-u)+q(i+1,j)*u)*(1-v)+(q(i,j+1)*(1-u)+q(i+1,j+1)*u)*v
def splat(E,xs,ys,col,s=.55):
    """Adds small soft dots; xs, ys in pixels, col linear light per dot."""
    h,w,_=E.shape; r=int(np.ceil(s*3)); X=np.floor(xs).astype(int); Y=np.floor(ys).astype(int)
    for dy in range(-r,r+1):
        for dx in range(-r,r+1):
            px,py=X+dx,Y+dy; ok=(px>=0)&(px<w)&(py>=0)&(py<h); g=np.exp(-((px+.5-xs)**2+(py+.5-ys)**2)/(2*s*s))
            np.add.at(E,(py[ok],px[ok]),(col*g[:,None])[ok])
def line(E,a,b,col,s,cb=None):
    """A soft streak from a to b (pixels), its light fading from cb to col."""
    n=max(2,int(np.hypot(b[0]-a[0],b[1]-a[1])*1.6)); t=np.linspace(0,1,n)[:,None]; c=col*t+(cb if cb is not None else col)*(1-t)
    splat(E,a[0]+(b[0]-a[0])*t[:,0],a[1]+(b[1]-a[1])*t[:,0],c,s)

def star(n,rays,core,halo,ss=4):
    """White star on n pixels: rays are (angle, length 0..1, width in pixels, strength)."""
    x,y,r,_=grid(n*ss); px=2/n; v=np.exp(-(r/(core*px))**2)+halo[0]*np.exp(-(r/halo[1])**2)
    for a,l,w,s in rays:
        u=x*np.cos(a)+y*np.sin(a); q=-x*np.sin(a)+y*np.cos(a); t=np.clip(u/l,0,1); ww=w*px*(1-t)**.7+1e-4
        v=v+s*(1-t)**1.1*(u>0)*np.exp(-(q/ww)**2)
    return np.clip(v,0,1.15).reshape(n,ss,n,ss).mean((1,3)).clip(0,1)
def tinge(v,edge,mid=.55):
    e=np.array([int(edge[i:i+2],16)/255 for i in(1,3,5)]); t=np.clip(v/mid,0,1)[...,None]; return e*(1-t)+t
def sparkles():
    L=np.array([.97,.62,.86,.56,.93,.66,.82,.54]); x,y,r,a=grid(32); F=[]; C=[]; tips=np.array([[.62,.86,1.],[1.,.74,.92]])
    for f,(k,core,h) in enumerate(((1.,1.25,.50),(.88,1.2,.44),(.68,1.05,.36),(.84,1.15,.42))):
        rot=.10+f*.21; jit=np.array([.0,.07,-.05,.06,.04,-.08,.03,-.04]); l=L*k*(1+.10*np.sin(np.arange(8)*2.4+f*1.7)); v=star(32,[(i*TAU/8+rot+jit[i],min(l[i],.97),.95,1.) for i in range(8)],core,(h,.17))
        near=np.rint((a-rot)/(TAU/8)).astype(int)%2; tip=tips[near]; t=step(.22,.62,r)[...,None]; F.append(v); C.append(1-t*(1-tip))
    for i in range(4): put(f'particle/sparkle_{i}',C[i],F[i])
    put('block/sparkle',np.hstack(C),np.hstack(F))
def turning(n,lens,t,w,core,halo,wob=0,seed=0):
    """Uneven rays that turn by one place in a full loop, each growing into the next one's length: it repeats without a jump."""
    k=len(lens); g=np.random.default_rng(seed); ph=g.random(k)*TAU; ex=g.normal(size=k)*.16; rays=[]
    for i in range(k):
        m=lambda q:q[i]*(1-t)+q[(i+1)%k]*t
        rays.append(((i+t)*TAU/k+m(ex),m(lens*(1+wob*np.sin(TAU*t*2+ph))),w,.95))
    return star(n,rays,core,halo)
def bore():
    L=np.array([.95,.5,.78,.42,.9,.6,.98,.46,.7])
    for f in range(16):
        v=turning(32,L,f/16,1.7,2.5,(.42,.40),.12,3); v=v*step(1.05,.8,grid(32)[2]); light(f'particle/bore_sparkle_{f}',lin(tinge(v,'#5ceaff',.85))*(v**1.25)[...,None],.13)
def cores():
    L=np.array([.95,.4,.66,.34,.88,.48,.74]); W=np.zeros((64,256,4)); g=np.random.default_rng(8)
    dots=[(g.random()*TAU,.35+.45*g.random(),g.random()) for _ in range(9)]
    for f in range(16):
        v=turning(32,L,f/16,1.0,2.6,(.5,.36),.2,5); x,y,r,_=grid(32)
        for a,d,p in dots:
            b=max(0,np.sin(TAU*(f/16+p)))**3; dd=d*(.85+.15*np.sin(TAU*(f/16+p))); v=v+b*.9*np.exp(-((x-np.cos(a)*dd)**2+(y-np.sin(a)*dd)**2)/(2*(.6/16)**2))
        v=np.clip(v,0,1)*step(1,.84,r); j,i=f//8*32,f%8*32; W[j:j+32,i:i+32,:3]=lin(tinge(v,'#5ceaff',.8))*(v**1.25)[...,None]
    light('block/wisp_core',W[...,:3],.13)
def bubbles():
    x,y,r,a=grid(160); X=lambda v:v.reshape(16,10,16,10).mean((1,3)).clip(0,1); p=1/8
    ring=np.exp(-((r-.78)/.075)**2)*(.62+.3*np.cos(a+2.3)); gl=np.exp(-(((x+.36)/.17)**2+((y+.38)/.14)**2))+.5*np.exp(-((x-.36)**2+(y-.4)**2)/.012)
    f0=X(ring+gl+.05*(r<.78)); g=np.random.default_rng(4); v=np.exp(-(r/.20)**2)*1.1+.34*np.exp(-(r/.52)**3)
    for i in range(9):
        b=i*TAU/9+.12; l=(.98,.80,.92,.74,.95,.84,.98,.76,.88)[i]; u=x*np.cos(b)+y*np.sin(b); q=-x*np.sin(b)+y*np.cos(b); v=v+np.exp(-(q/.052)**2)*step(.1,.25,u)*step(l,l-.35,u)*.85
    f1=X(v); v=0*r
    for i in range(9):
        b=i*TAU/9+g.random()*.4; d=.62+.26*g.random(); v=v+np.exp(-((x-np.cos(b)*d)**2+(y-np.sin(b)*d)**2)/.0075)*(.45+.3*g.random())
    f2=X(v*1.1); f3=np.zeros((16,16)); f3[2,11]=f3[12,3]=f3[9,14]=.14
    for i,f in enumerate((f0,f1,f2,f3)): put(f'particle/bubble_{i}',np.array([.95,.985,1.]),f)
def smokes():
    n=16*8; x,y,r,a=grid(n); ramp=np.array([hx(h) for h in('#1e1914','#3a322a','#5c5246','#82766a','#aa9f91','#cdc4b6')]); X=lambda v:v.reshape(16,8,16,8,-1).mean((1,3))
    lobes=[(.02,.02,.46),(.30,-.42,.36),(-.34,-.34,.42),(.48,.14,.36),(-.44,.26,.37),(.10,.46,.38)]
    for f in range(4):
        C=np.zeros((n,n,3)); al=np.zeros((n,n))
        for i,(cx,cy,R) in enumerate(lobes):
            w=TAU*f/4+i*1.9; t=.20*np.sin(w); cx,cy=cx*np.cos(t)-cy*np.sin(t)+.045*np.cos(w),cx*np.sin(t)+cy*np.cos(t)+.045*np.sin(w); q=R*(1+.08*np.sin(w+1)); d=np.hypot(x-cx,y-cy)/q; lit=-((x-cx)+(y-cy))/q/1.414
            z=np.clip(.46+.46*lit+.30*step(.55,.95,d)*np.clip(lit,-1,1)-.10*(x+y)/2+.02*i,0,.999)*5; k=z.astype(int); u=(z-k)[...,None]; c=ramp[k]*(1-u)+ramp[k+1]*u; m=step(1.0,.93,d); C=C*(1-m[...,None])+c*m[...,None]; al=np.maximum(al,m*(.75-.13*step(.55,1.,d)*(1-al)))
        a16=X(al)[...,0]; c16=X(C*al[...,None])/np.maximum(a16,1e-6)[...,None]; put(f'particle/smoke_{f}',srgb(c16),a16)
RUNES=['20>02 02>24;42 22','11>31 21>24 24>42;04','00>21 40>21 13>33;04 44','20>24 20>42 24>02;44','10>12 12>32 32>30 22>24;04','20>42 42>24 24>02;22','10>30 30>12 12>34;04','01>21 21>23 23>43;40 04',
 '10>14 12>30;34 32','00>40 20>13 13>33;04','21>03 21>43 10>30;23','30>11 11>13 13>34;32','00>44 40>22;04','20>24 02>42;00 44','10>14 10>32 32>12;34','02>20 20>42 02>42;14 34']
def runes():
    S=8; A=[]
    for q in RUNES:
        ls,ds=q.split(';'); y,x=np.mgrid[:16*S,:16*S]/S+.5/S; P=lambda s:(3.6+int(s[0])*2.2,2.7+int(s[1])*2.65); d=np.full(x.shape,99.)
        for l in ls.split():
            (ax,ay),(bx,by)=map(P,l.split('>')); t=np.clip(((x-ax)*(bx-ax)+(y-ay)*(by-ay))/((bx-ax)**2+(by-ay)**2),0,1); d=np.minimum(d,np.hypot(x-ax-t*(bx-ax),y-ay-t*(by-ay))-.72)
        for k in ds.split(): cx,cy=P(k); d=np.minimum(d,abs(x-cx)+abs(y-cy)-1.15)
        v=np.clip(.5-d*S/2,0,1)+.24*np.exp(-np.maximum(d,0)/.8)*(d>0); A.append(v.reshape(16,S,16,S).mean((1,3)).clip(0,1))
    for i,v in enumerate(A): put(f'particle/rune_{i}',1.,v)
    put('block/runes',1.,np.vstack([np.hstack(A[i:i+4]) for i in(0,4,8,12)]))
def burst():
    g=np.random.default_rng(77); N=460; z=g.uniform(-1,1,N); a=g.random(N)*TAU; q=np.sqrt(1-z*z); dx,dy=np.cos(a)*q,np.sin(a)*q
    R=np.clip(g.normal(.60,.17,N),.18,.93)*63; tau=g.uniform(2.6,6.5,N); life=np.clip(g.normal(20,6,N),6,30.5); ph=g.random(N)*TAU; amp=g.uniform(.35,1.,N)**1.5; cur=g.normal(0,.35,N)
    ks=[0,3,7,12,18,31]; cs=np.array([hx(h) for h in('#d8ffd0','#8cf59a','#8fdcd8','#8f80ff','#8c3cff','#7a14f4')])
    for f in range(32):
        E=np.zeros((128,128,3)); t=f+.6
        def at(t): d=R*(1-np.exp(-t/tau)); s=cur*(t/31); return 64+d*(dx*np.cos(s)-dy*np.sin(s)),64+d*(dx*np.sin(s)+dy*np.cos(s))+.0035*t*t*amp
        back=np.maximum(0,t-2.6-.8*np.exp(-t/4)); col=np.array([np.interp(t,ks,cs[:,i]) for i in range(3)])
        hold=step(0,5,life+11-t)*(life>8); late=step(5.5,9.5,t); wh=np.interp(t,[7,13],[.5,.20]); br=(np.clip(1-t/life,0,1)**.8*(1-late)+hold*.60*late)*(.62+.38*np.sin(ph+t*1.9))*amp*np.interp(t,[0,3,8,16,31],[.7,1.7,1.8,2.3,2.2]); on=br>.004
        for k in range(9):
            u=k/8; X,Y=at(back+(t-back)*u); splat(E,X[on],Y[on],(col*(.25+.75*u)**2*.42)[None]*br[on,None],.52)
        X,Y=at(t); splat(E,X[on],Y[on],(col*(1-wh)+wh)[None]*br[on,None]*.55,.5+.13*late)
        x,y,r,_=grid(128); fl=np.interp(t,[0,1.2,3,6,10],[1.0,1.35,.5,.1,0]); w=np.interp(t,[0,2,6],[.10,.21,.3]); E+=fl*step(1,.45,r)[...,None]*(np.exp(-(r/w)**2)[...,None]*(hx('#e8ffe4'))+.35*np.exp(-(r/(w*1.8))**2)[...,None]*hx('#7cf08c'))
        g2=step(4,8.5,t)*(1+.12*np.sin(t*1.7)); E+=g2*(np.exp(-(r/.050)**2)[...,None]*hx('#f4e8ff')*1.1+.42*np.exp(-(r/.12)**2)[...,None]*hx('#a050ff')+.10*np.exp(-(r/.30)**2)[...,None]*hx('#7a28ff'))
        E=np.clip(E*np.interp(f,[0,25,31],[1,1,0])*step(1,.93,r)[...,None],0,1); light(f'particle/burst_{f}',E,.12)
def round_glow(n,edge=1.):
    r=grid(n)[2]/edge; return np.clip(1.15*np.exp(-(r/.56)**2.3)*step(1.0,.8,r),0,1)
def wisps():
    v=round_glow(32); put('particle/wisp',1.,v); put('block/bolt_glow',1.,v)
    r=grid(32)[2]; put('block/bolt_core',1.,np.clip(1.15*np.exp(-(r/.215)**2.4),0,1)*(r<.5))
    N=noise((16,32,32),1,1.6,31,7); W=np.zeros((256,256,2)); x,y,r,a=grid(64)
    for f in range(16):
        s=np.sin(TAU*f/16); n=sample(N[f],.5+.22*np.cos(a)*(1+.5*r),.5+.22*np.sin(a)*(1+.5*r)); q=r*(1-.05*s)+n*.055*step(.1,.6,r)
        v=np.exp(-(q/.40)**2)*.72+.34*np.exp(-(q/.17)**2)*(1+.2*s); v+=.10*np.exp(-((q-.62)/.10)**2)*(1+.5*np.clip(n,-1,1)); v*=step(.98,.62,q)*step(1,.86,r); j,i=f//4*64,f%4*64; W[j:j+64,i:i+64,0]=np.clip(v,0,1)
    v=W[...,0]; [light(k,(v**1.35)[...,None]*np.ones(3),.12) for k in ('block/wisp','entity/wisp')]
def aura(key,seed,shape):
    n=256; x,y,r,a=grid(n); N=[noise((n,n),1,2.6,seed+i,14) for i in range(6)]; u,v=x*.5+.5,y*.5+.5; w=.085
    u1,v1=u+w*N[0],v+w*N[1]; u2,v2=u+w*1.5*sample(N[2],u1,v1),v+w*1.5*sample(N[3],u1,v1)
    f1=sample(N[4],u2,v2); f2=sample(N[5],u2*1.0+.13,v2+.37); fine=sample(noise((n,n),4,1.9,seed+9),u2,v2)
    fold=lambda q,k:np.abs(((q*k)%1)*2-1)
    ridge=.62*fold(f1+.10*fine,.62)**4.5+.55*fold(f2+.3+.10*fine,.85)**6; veil=.5*(1-fold(f1+.10*fine+.25,.62))+.5*fold(f2+.06*fine,.85)
    warp=.10*f1+.09*f2+.03*fine
    if shape==1:
        d=np.hypot(x+.04,y-.04)/.98; arm=np.cos(a-1.0-3.0*r); env=step(.80,.26,d-.17*arm*step(.1,.5,r)+warp); hot=((-.36,-.20,.24),(.20,.40,.17))
    elif shape==2:
        c,q=np.cos(-.55),np.sin(-.55); X,Y=x*c-y*q,x*q+y*c; Y=Y+.22*np.sin(X*3.3); env=step(.80,.28,np.sqrt((X/1.14)**2+(Y/.74)**2)+warp*1.0); hot=((.44,-.22,.22),(-.40,.34,.20))
    else:
        d=r/(1+.17*np.cos(3*(a+.5)+.9*N[5])+.13*np.cos(2*a-1.1)); env=step(.86,.24,d+warp*1.5); hot=((.05,-.42,.22),(.34,.32,.18),(-.42,.16,.15))
    env=env*step(.95,.74,r+.03*fine); H=sum(np.exp(-(((x-p)**2+(y-q)**2)/s**2)) for p,q,s in hot); mid=1-.42*np.exp(-(r/.20)**2)
    V,M_,C,B=hx('#5a30f0'),hx('#dc38dc'),hx('#30c0f4'),hx('#3a58f8'); h=np.clip(.5+.40*sample(N[1],u1+.2,v1)+.14*f2,0,1)[...,None]
    col=np.where(h<.34,C+(B-C)*step(0,.34,h),np.where(h<.6,B+(V-B)*step(.34,.6,h),V+(M_-V)*step(.6,.92,h)))
    dens=env*(.16+.62*veil**1.3+.26*np.clip(ridge,0,1))*(.85+.95*H)*mid; lightin=env**1.2*ridge**1.25*(.42+1.7*H)*mid
    F=np.fft.fftfreq(n); K=np.exp(-2*(np.pi*4.5)**2*(F[:,None]**2+F[None]**2)); soft=np.fft.ifft2(np.fft.fft2(lightin)*K).real.clip(0)
    E=col*(dens*1.35)[...,None]+(lightin*.62)[...,None]*(.45*col+.55*hx('#c4dcff'))+soft[...,None]*(.6*col+.12*hx('#c4dcff'))
    light(key,(1-np.exp(-1.5*E))*.90,.13,.9)
def pure():
    n=256; x,y,r,a=grid(n); g=np.random.default_rng(5); px=2/n; E=np.zeros((n,n,3)); G,O,W=hx('#ffc23a'),hx('#ff7a14'),hx('#fff2cc')
    for i in range(760):
        b=(i+g.random()*1.6)*TAU/760; l=np.clip(g.normal(.52,.105)+.05*np.sin(7*b+1)+.035*np.sin(17*b),.28,.84); s=g.uniform(.2,1)**1.4; w=g.uniform(.40,.8)*px
        u=x*np.cos(b)+y*np.sin(b); q=-x*np.sin(b)+y*np.cos(b); on=(u>.08)&(abs(q)<4*px)&(u<l); t=np.clip(u[on]/l,0,1); v=s*(1-t)**.75*np.exp(-(q[on]/(w*(1.25-.5*t)))**2); k=step(.45,.95,t)[:,None]; k0=step(.27,.10,u[on])[:,None]; E[on]+=(((G*(1-k)+O*k)*(1-k0)+W*k0)*v[:,None])*(.80*step(0,.30,u[on])+.12)[:,None]
    E+=np.exp(-(r/.12)**2.2)[...,None]*hx('#fffaf0')*1.5+.50*np.exp(-(r/.29)**2)[...,None]*hx('#ffd060')+.13*np.exp(-(r/.50)**2)[...,None]*hx('#ff9a28'); light('block/pure',np.clip(E*step(.95,.7,r)[...,None],0,1)*.92,.13)
def chaos():
    n=256; x,y,r,a=grid(n); g=np.random.default_rng(9); E=np.zeros((n,n,3)); cs=[hx(h) for h in('#38d8f4','#7a48f4','#f45cc8','#5a78f8','#b03cf0')]
    A=noise((n,n),2,1.7,12)
    for i in range(300):
        arm=g.integers(5); b=arm*TAU/5+g.normal()*.30; r0=g.uniform(.03,.62); ln=g.uniform(.08,.34); t=np.linspace(0,1,60); R=r0+ln*t; th=b+3.4*R**.75+g.normal()*.05
        c=cs[(arm+(g.random()<.22)*g.integers(1,5))%5]; k=np.sin(np.pi*t)**.8*g.uniform(.25,1)**1.6*step(.96,.45,R)*1.0
        splat(E,128+np.cos(th)*R*128,128+np.sin(th)*R*128,c[None]*k[:,None]*.6,g.choice([.6,.75,1.1]))
    ang=a-3.4*r**.75; fog=np.clip(.5+.5*np.cos(5*ang)+.3*A,0,1.4)*step(.80,.05,r+.05*A)*.20; w=(ang/TAU*5)%5; i=np.rint(w).astype(int)%5; f=np.floor(w).astype(int)%5; t=(w-np.floor(w))[...,None]; C=np.array(cs); E+=fog[...,None]*(C[f]*(1-t)+C[(f+1)%5]*t)
    N=46; b=g.random(N)*TAU; R=g.uniform(.2,.86,N); s=g.uniform(.3,1,N)
    for k in range(5): th=b-.012*k; splat(E,128+np.cos(th)*R*128,128+np.sin(th)*R*128,hx('#ff9a30')[None]*(s*(1-k/5)*1.1)[:,None],.75)
    splat(E,128+np.cos(b)*R*128,128+np.sin(b)*R*128,hx('#ffe6b0')[None]*(s*.7)[:,None],.5)
    E+=np.exp(-(r/.10)**2)[...,None]*hx('#f0e4ff')*1.1+.25*np.exp(-(r/.26)**2)[...,None]*hx('#9a78ff'); light('block/chaos',np.clip(E*step(.98,.8,r)[...,None],0,1)*.9,.13)
def aura_lock():
    n=256; x,y,r,a=grid(n); N=noise((n,n),1,2.2,14); R=.90; film=.55*N+1.3*np.cos(a+.6)+2.4*np.sqrt(np.clip(1-(r/R)**2,0,1)); hue=np.stack([.5+.5*np.cos(TAU*(film*.33+p)) for p in(0,.36,.68)],-1)**1.4
    ins=step(R+.006,R-.006,r); rim=ins*np.exp(-(R-r)/.030)*.62+np.exp(-((r-R+.012)/.010)**2)*.40; body=ins*(.006+.075*(r/R)**6)
    E=(hue*.8+.2*hx('#d8ecff'))*rim[...,None]*(.62+.38*np.cos(a+2.36)[...,None])+hue*body[...,None]
    hr=np.exp(-((r-.68)/.052)**2)*np.exp(-((np.angle(np.exp(1j*(a+2.30))))/.34)**2)*.42; lo=np.exp(-((r-.74)/.03)**2)*np.exp(-((np.angle(np.exp(1j*(a-.85))))/.22)**2)*.12
    light('block/aura_lock',np.clip(E+(hr+lo)[...,None]*hx('#eef8ff'),0,1),.12)
def vortex():
    n=512; x,y,r,a=grid(n); g=np.random.default_rng(41); f=np.fft.fftfreq(1024)*1024; k=np.fft.fftfreq(128)*128; F=np.fft.fft2(g.normal(size=(128,1024)))
    def streak(lo,hi,b,seed):
        G=np.fft.fft2(np.random.default_rng(seed).normal(size=(128,1024))); m=np.abs(f)[None]; w=np.where((m>=lo)&(m<=hi),1/np.maximum(m,1)**b,0)*np.exp(-(k[:,None]/3.5)**2); q=np.fft.ifft2(G*w).real; return (q-q.mean())/q.std()
    p=(a+3.1*np.log(r+.10))/TAU; big=sample(streak(2,7,1.0,41),p,r*.5+.2); mid=sample(streak(7,30,.8,42),p,r*.6+.5); fine=sample(streak(24,90,.5,43),p,r*.7)
    v=np.clip(.52+.07*big+.12*mid+.13*fine,0,1.2); ring=step(.17,.36,r)*(.42+.58*step(.95,.42,r)); hue=np.clip(.45+.22*big+.16*mid,0,1)[...,None]
    base=hx('#6a1cf0')*(1-hue)+hx('#2a4cff')*hue; out=step(.45,.80,r)[...,None]; base=base*(1-out)+hx('#7a24e8')*out
    C=base*(ring*(v**1.5)*1.75)[...,None]+(np.clip(v-.66,0,1)**1.3*ring*1.7)[...,None]*hx('#a8a0ff')+base*(.16*step(.14,.40,r))[...,None]+hx('#040109')
    al=step(.99,.52,r+.018*big+.018*mid); al=al*(1-(.30*step(.35,.75,r)*np.clip(1.1-v*1.3,0,1)))
    q=lambda z:z.reshape(256,2,256,2,-1).mean((1,3)); A_=q(al)[...,0]; put('block/vortex',srgb(np.clip(q(C*al[...,None])/np.maximum(A_,1e-6)[...,None],0,1)),A_)
def stars():
    g=np.random.default_rng(101); E=np.zeros((256,256,3)); T=[hx(h) for h in('#ffffff','#d4e4ff','#fff0dc','#e4d8ff')]
    def dot(x,y,c): E[y%256,x%256]=np.maximum(E[y%256,x%256],c)
    P=[]
    while len(P)<560:
        p=g.integers(0,256,2)
        if all(min(abs(p[0]-q[0]),256-abs(p[0]-q[0]))+min(abs(p[1]-q[1]),256-abs(p[1]-q[1]))>5 for q in P): P.append(p)
    for i,(px,py) in enumerate(P):
        c=T[g.integers(4)]
        if i<16: b,arms=1.,.22
        elif i<70: b,arms=g.uniform(.5,.9),.055
        elif i<230: b,arms=g.uniform(.12,.4),0
        else: b,arms=g.uniform(.015,.09),0
        dot(px,py,c*b)
        for ex,ey in((1,0),(-1,0),(0,1),(0,-1)):
            if arms: dot(px+ex,py+ey,c*b*arms)
            if i<6: dot(px+2*ex,py+2*ey,c*.035)
    put('block/star_field',srgb(E),np.ones((256,256)),'RGB')
    a=noise((64,64),4,.9,51); b=noise((64,64),3,1.2,52); k=np.clip(.5+.24*a,0,1)[...,None]; q=np.clip(.5+.3*b,0,1)[...,None]
    c=np.array([.36,.02,.74])*(1-k)+np.array([.78,.12,1.])*k; c=c*(1-.28*q)+np.array([.38,.06,1.])*.28*q; put('block/star_tunnel',c,np.ones((64,64)),'RGB')
def beams():
    n=32; x=(np.arange(n)+.5)/n*2-1; x=np.broadcast_to(x,(n,n)); A=noise((n,n),1,1.0,61,9); B=noise((n,n),1,1.2,62,6)
    e=np.exp(-(abs(x)/.70)**3.6)*step(1,.80,abs(x)); k=e*np.clip(.62+.24*A,.15,1); h=np.clip(.5+.42*B,0,1)[...,None]; col=hx('#7a3cf0')*(1-h)+hx('#48c4ec')*h
    light('block/beam',col*(k*.62)[...,None]+(np.clip(k-.68,0,1)*.7)[...,None]*np.array([.8,.85,1]),.12)
    B=noise((n,n),1,1.1,63,10); w=np.exp(-(abs(x)/.56)**2.8)*step(.92,.6,abs(x)); g=np.clip(.80+.085*B,.5,.95); put('block/beam1',np.repeat(g[...,None],3,2)*np.array([.985,.99,1.]),np.clip(w*(.95+.05*B),0,.97))
    n=64; y,x=np.mgrid[:n,:n]; x=(x+.5)/n*2-1; y=(y+.5)/n; A=noise((n,n),1,1.8,64,8); D=noise((n,n),2,1.2,65,12); N=sample(D,x*.22+.5,y)
    mid=.055*np.sin(TAU*y)+.03*np.sin(TAU*2*y+1)+.0*A; q=x-mid*step(0,.3,abs(x)+.12); core=np.exp(-(abs(q)/.13)**1.7)*.82*(1+.10*np.sin(TAU*y))
    li=np.zeros((n,n))
    for amp,ph,m,wd in((.23,.0,1,.055),(-.21,.45,1,.055),(.13,.7,2,.045),(-.15,.25,2,.045)): c=amp*np.sin(np.pi*((y*m+ph)%1))**1.0; li=li+np.exp(-((x-c)/wd)**2)*np.sin(np.pi*((y*m+ph)%1))**1.2*.42
    v=np.clip(np.maximum(core,0)+li+.28*np.exp(-(abs(x)/.42)**2)*(1+.35*np.clip(N,-1.5,1.5)),0,.88)*step(.95,.6,abs(x)); put('block/beam2',1.,v)
def make():
    sparkles(); bore(); cores(); bubbles(); smokes(); runes(); burst(); wisps()
    for i,s in((1,201),(2,317),(3,433)): aura(f'block/aura_{i}',s,i)
    pure(); chaos(); aura_lock(); vortex(); stars(); beams()
NORMAL={'vortex','smoke'}


if __name__ == '__main__':
    make()
