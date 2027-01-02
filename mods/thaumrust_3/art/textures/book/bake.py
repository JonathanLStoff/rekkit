"""Draws ThaumRust 3's research map, Thaumonomicon pages, parchment and HUD sheet.

    py -3 mods/thaumrust_3/art/textures/book/bake.py

Needs numpy and Pillow, and the runes and sparks that ../effects/bake.py makes. A second run
gives the same pictures.
"""
import sys
from pathlib import Path

from PIL import ImageFilter

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "effects"))
sys.dont_write_bytecode = True
from bake import *


def save_image(key, image):
    image.save(OUT / f"{key}.png", optimize=True)


def rgb(h): return np.array([int(h[i:i+2],16) for i in(1,3,5)],float)/255
def img(a): return Image.fromarray(np.rint(np.clip(a,0,1)*255).astype(np.uint8),'RGBA')
def down(a,s): h,w=a.shape[:2]; p=a.copy(); p[...,:3]*=p[...,3:]; p=p.reshape(h//s,s,w//s,s,4).mean((1,3)); p[...,:3]/=np.maximum(p[...,3:],1e-6); return p
def spr(rows,pal,w=None):
    w=w or len(rows[0]); im=Image.new('RGBA',(w,len(rows)))
    for y,r in enumerate(rows):
        assert len(r)==w,(y,len(r),r)
        for x,c in enumerate(r):
            if c!='.': im.putpixel((x,y),_h(pal[c]))
    return im
def _h(c): return tuple(int(c[i:i+2],16) for i in(1,3,5))+((int(c[7:9],16) if len(c)==9 else 255),)

# ---------- the map's frame ----------
W5=['#1d140e','#33251b','#3f2f22','#4a3829','#523f2e','#5b4733','#6b553d']
def beam(n,t,seed,hang):
    """A squared greatwood beam n long and t thick, lying: rows are its grain."""
    g=np.random.default_rng(seed); T=np.zeros((t,n),int); base=[0,5,4]+[3]*(t-6)+[2,1,0]
    for y in range(t):
        T[y]=base[y]
        if 2<y<t-3:
            x=0
            while x<n:
                l=int(g.integers(5,26)); k=int(g.choice([2,3,3,3,4,4])); T[y,x:x+l]=k; x+=l
        elif y in(1,2,t-3):
            for _ in range(n//14): x=int(g.integers(0,n)); T[y,x:x+int(g.integers(2,7))]+=(-1 if y<3 else 1)
    for _ in range(n//34):
        x=int(g.integers(4,n-10)); y=int(g.integers(4,t-5)); T[y,x:x+int(g.integers(5,12))]=1
    return T
def carve(T,k,x,y):
    v=np.asarray(Image.open(OUT/f'particle/rune_{k}.png').convert('RGBA').getchannel('A'))/255>.5; ys,xs=np.nonzero(v)
    for a,b in zip(ys,xs):
        if not v[min(a+1,15),b] or not v[a,min(b+1,15)]: 
            q,r=y+a+1,x+b+1
            if 2<q<T.shape[0]-3 and 0<=r<T.shape[1]: T[q,r]=5
    for a,b in zip(ys,xs):
        q,r=y+a,x+b
        if 1<q<T.shape[0]-2: T[q,r]=0
JOINT=['kkkkkkkkkkkkkkkkkk..','kgffffffffffffffdk..','kfeeeeeeeeeeeeeedk..','kfeccccccccccccedk..','kfecbbbbbbbbbbbcdk..','kfecbbbkkkkbbbbcdk..','kfecbbkpqvskbbbcdk..','kfecbkpqvvvskbbcdk..','kfecbkqvvvvskbbcdk..','kfecbkvvvvsskbbcdk..','kfecbkvvvsstkbbcdk..','kfecbbksssskbbbcdk..','kfecbbbkkkkbbbbcdk..','kfecbbbbbbbbbbbcdk..','kfecbbbbbbbbbbccdk..','kfeccccccccccccckk..','kedddddddddddddkk...','kkkkkkkkkkkkkkkk....','....................','....................']
JP=dict(k='#15101c',b='#2a2638',c='#353046',d='#252132',e='#454058',f='#5a546e',g='#746e88',p='#e8ccff',q='#c08cec',v='#8a5cb8',s='#5c3488',t='#3c1f60')
def plaques():
    o=np.zeros((26,112,4)); y,x=np.mgrid[:26,:26]; g=np.random.default_rng(3); n=g.random((26,26))
    def put(at,m,c): o[:,at:at+26][m]=np.r_[rgb(c),1]
    def tile(at,ins,edge,pal,nb):
        """ins: how deep inside (pixels, 0 the rim); lit from the top left."""
        k,hi,lh,mid,lo,pn,pd,pl=pal; put(at,ins>=0,k); s=(x+y)<25
        put(at,(ins==1)&s,hi); put(at,(ins==1)&~s,lo); put(at,(ins==2)&s,lh); put(at,(ins==2)&~s,mid); put(at,(ins==3)&s,pd); put(at,(ins==3)&~s,lh); put(at,ins>=4,pn); put(at,(ins>=4)&(n<nb),pd); put(at,(ins>=4)&(n>1-nb),pl)
    sq=np.minimum(np.minimum(x,25-x),np.minimum(y,25-y))-2; cut=np.minimum(np.minimum(x+y,25-x+y),np.minimum(x+25-y,50-x-y))-6; q=np.minimum(sq,cut)
    tile(0,q,0,('#1d1a2a','#c0bec8','#a4a2b0','#8c8a9c','#5c5870','#76748a','#6c6a80','#807e94'),.12)
    d=np.floor(11.4-np.hypot(x-12.5,y-12.5)).astype(int); tile(54,d,0,('#1d1a2a','#b4b0c4','#9a96ac','#7c7890','#4e4a62','#66627a','#5c5870','#706c86'),.12)
    # torn parchment
    h=np.random.default_rng(11); jag=np.zeros((26,26),int); t=[h.integers(0,2,26) for _ in range(4)]; p=np.minimum(np.minimum(x-t[0][y],25-x-t[1][y]),np.minimum(y-t[2][x],25-y-t[3][x]))-2; p=np.minimum(p,cut+1)
    put(86,p>=0,'#5e4422'); put(86,p>=1,'#c39c60'); put(86,p>=2,'#dcbf88'); put(86,p>=3,'#ead29c'); put(86,(p>=3)&(n<.10),'#e0c48c'); put(86,(p>=3)&(n>.92),'#f4e2b4'); s=(x+y)<25; put(86,(p==1)&s,'#ecd6a4'); put(86,(p==1)&~s,'#a87c44')
    # four corner marks
    C=['kkkkkkkkk','khhhhhmdk','khmmmmdk.','khmkkkk..','khmk.....','khmk.....','kmdk.....','kdk......','kk.......']; P=dict(k='#2a1a08',h='#fcdc70',m='#c8943a',d='#8a5c1c')
    c=spr(C,P); c.putpixel((3,3),_h('#c08cec'))
    m=Image.new('RGBA',(26,26))
    for i,(cx,cy) in enumerate(((0,0),(17,0),(0,17),(17,17))):
        r=c.copy()
        if cx: r=r.transpose(0)
        if cy: r=r.transpose(1)
        a=np.asarray(r).copy()
        if cx and cy: # the far corner lies in shade
            for f,t_ in(('#fcdc70','#c8943a'),): a[(a[...,:3]==_h(f)[:3]).all(-1)]=_h(t_)
        m.paste(Image.fromarray(a,'RGBA'),(cx,cy))
    o[:,26:52]=np.asarray(m)/255.
    return img(o)
def frame():
    im=Image.new('RGBA',(256,256)); lut=np.array([_h(c) for c in W5],np.uint8); order=[5,12,0,9,3,14,7,10,1,6,13,2,8,15,4,11]
    top=beam(256,17,1,0); bot=beam(256,17,2,0); le=beam(230,16,3,0); ri=beam(230,16,4,0); r=iter(order*4)
    for T,n in((top,8),(bot,8)):
        for i in range(n): carve(T,next(r),30+i*26,1)
    side=[]
    for T in(le,ri): # upright beams: grain turned, runes stand upright
        T=T.T.copy(); 
        for i in range(7): 
            B=np.vstack([np.full((3,16),3)]*0+[T]); carve_up(B,next(r),0,28+i*26); T=B
        side.append(T)
    im.paste(Image.fromarray(lut[side[0]],'RGBA'),(0,0)); im.paste(Image.fromarray(lut[side[1]],'RGBA'),(240,0))
    im.paste(Image.fromarray(lut[top],'RGBA'),(0,0)); im.paste(Image.fromarray(lut[bot],'RGBA'),(0,213))
    j=spr(JOINT,JP)
    for x,y in((0,0),(238,0),(0,212),(238,212)): im.paste(j,(x,y),j)
    a=np.asarray(im).copy()  # soft shade of the frame on the map
    for y in range(17,213):
        for x in range(16,240):
            if a[y,x,3]==0:
                d=min((x-16)*1.0,(y-17)*.8,(239-x)*1.5,(212-y)*1.5); v=150*(1-d/7)**1.6 if d<7 else 0
                if v>3: a[y,x]=(8,3,14,int(v))
    im=Image.fromarray(a,'RGBA'); im.paste(plaques(),(0,230)); save_image('gui/gui_research',im)
def carve_up(T,k,x,y):
    v=np.asarray(Image.open(OUT/f'particle/rune_{k}.png').convert('RGBA').getchannel('A'))/255>.5; ys,xs=np.nonzero(v)
    for a,b in zip(ys,xs):
        if x+b+1<14 and not (a<15 and b<15 and v[a+1,b+1]): T[y+a+1,x+b+1]=5
    for a,b in zip(ys,xs): T[y+a,x+b]=0

# ---------- the ten icons ----------
def glow_icon(kind):
    x,y,r,a=grid(160); E=np.zeros((160,160,3)); al=np.zeros((160,160))
    if kind=='sun':
        for i in range(8):
            b=i*TAU/8; L=(.98,.84)[i%2]; u=x*np.cos(b)+y*np.sin(b); q=np.abs(-x*np.sin(b)+y*np.cos(b)); al[(u>.3)&(u<L)&(q<.17*(1-(u-.40)/(L-.34))+.035)]=1
        t=np.clip((r-.42)/.5,0,1)[...,None]; E=rgb('#ffc83c')*(1-t)+rgb('#e07818')*t; disc=r<.50; al[disc]=1; k=step(.56,.12,np.hypot(x+.06,y+.06))[...,None]; E=np.where(disc[...,None],rgb('#f8b834')*(1-k)+rgb('#fffce4')*k,E)
    if kind=='all':
        ring=np.abs(r-.70)<.062; al[ring]=1; E[ring]=rgb('#c8943a'); E[ring&(x+y<0)]=rgb('#f4cc64'); disc=r<.46; al[disc]=1; k=step(.52,.05,np.hypot(x+.13,y+.13))[...,None]; E=np.where(disc[...,None],rgb('#6c34b4')*(1-k)+rgb('#fbeaff')*k,E)
        for i,h in enumerate(('#f4dc50','#f06a38','#d8506c','#e8e4f4','#4c9cf4','#58d070')): b=i*TAU/6-TAU/4; d=np.hypot(x-np.cos(b)*.74,y-np.sin(b)*.74)<.205; al[d]=1; E[d]=rgb(h)
    if kind=='aura':
        w=noise((160,160),2,2.0,21); w2=noise((160,160),2,2.0,22); q=r+.055*w; al=step(.98,.45,q)*.95; al=np.where(q<.42,1,al); t=np.clip(q/.9,0,1)[...,None]; h=np.clip(.5+.35*w2,0,1)[...,None]; o=rgb('#c848d8')*(1-h)+rgb('#5a4cf0')*h; E=rgb('#fff2ff')*(1-t)**2.2+o*(1-(1-t)**2.2)
        s=np.exp(-((r-.60)/.06)**2)*(np.cos(3*a+2+6*r)>.2); E=np.clip(E+.35*s[...,None],0,1)
    d=down(np.dstack([E,al]),10); 
    if kind!='aura': d[...,3]=np.where(d[...,3]>.45,1,0)
    q=np.rint(d[...,:3]*15)/15; d[...,:3]=q; im=img(d)
    if kind!='aura': im=outline(im,'#5a2a08' if kind=='sun' else '#170a2c')
    return im
def outline(im,c):
    a=np.asarray(im).copy(); m=a[...,3]>0; p=np.pad(m,1); n=p[:-2,1:-1]|p[2:,1:-1]|p[1:-1,:-2]|p[1:-1,2:]; e=n&~m; a[e]=_h(c); return Image.fromarray(a,'RGBA')
def furnace_icon():
    im=Image.new('RGBA',(16,16)); O=['#0c0a14','#17131f','#241e33','#3a3150']; N=['#1c0c10','#2c1418','#40202a','#5a2e36']; F=['#fff0a0','#ffc040','#f07818','#b83c10']
    for y in range(16):
        for x in range(16):
            X,Y=x+.5-8,y+.5; top=abs(X)/7+abs(Y-4.6)/3.6
            if top<=1:
                u=(X/7+(Y-4.6)/3.6+1)/2; v=(-X/7+(Y-4.6)/3.6+1)/2; i,j=min(2,int(u*3)),min(2,int(v*3)); c=O[2+((x+y)%3==0)] if (i+j)%2 else N[3-((x*2+y)%4==0)]
                if abs(X)<2.1 and abs(Y-4.6)<1.1: c=F[1] if abs(X)<1.1 else F[2]
            else:
                e=4.6+3.6*(1-abs(X)/7); b=e+7.2
                if abs(X)<7 and Y>=4.6 and Y<=b:
                    v=(Y-e)/7.2; u=(X+7)/7 if X<0 else X/7; i,j=min(2,max(0,int(u*3))),min(2,max(0,int(v*3))); L=X<0; c=(O[2] if (x+y)%3 else O[1]) if (i+j)%2 else (N[2] if y%2 else N[1])
                    if not L: c=(O[1] if (x+y)%3 else O[0]) if (i+j)%2 else (N[1] if y%2 else N[0])
                    if L and .24<u<.82 and .30<v<.80: d=max(abs(u-.53)/.29,abs(v-.55)/.25); c=F[0] if d<.45 else F[1] if d<.75 else F[2]
                else: continue
            im.putpixel((x,y),_h(c))
    return outline(im,'#0a060c')
I={
3:(['.....kkkkkk.....','...kkhhhhmmkk...','..khhmkkkkmmdk..','.khmkkppkkkkmdk.','.khkk.kvpk.kkdk.','khmk..kvpk..kmdk','khk..kvwvpk..kdk','khk..kvwvpk..kdk','kmk.kvwwvvpk.kdk','kmk.kvwvvvqk.kdk','kmmkkvvvvpqkkmdk','.kmk.kvvpqk.kdk.','.kmmkkkqqkkkmdk.','..kmmmkkkkmddk..','...kkmdddddkk...','.....kkkkkk.....'],
   dict(k='#1a0a26',h='#fcdc70',m='#c8943a',d='#8a5c1c',p='#a868e0',v='#8c44c8',w='#ecc8ff',q='#541e86')),
4:(['................','.....kkkk.......','.kkk.kcbk.kkk...','.kcbkkcbkkcbk...','..kbbccbbbbk....','..kkcbbbbbakk...','.kkcbbkkkbbakkk.','.kcbbkpvskbbbak.','.kbbbkvvskbbaak.','.kkkbkssskbbkkk.','...kbbkkkbaak...','..kcbbbbbbabak..','..kbakkbakkaak..','...kk.kbak.kk...','......kkk.......','................'],
   dict(k='#1c1410',c='#d8b070',b='#a87c40',a='#74521f',p='#f0d4ff',v='#a860e0',s='#5c3488')),
5:(['................','......kkkk......','......kddk......','.....kkkkkk.....','......kgwk......','......kgwk......','.....kggwwk.....','....kggggwwk....','...kggggggwwk...','..kgaaeaaaawwk..','..kabbbbebbabk..','.kabhbbbbbbbbck.','.kbbbebbbhbbcck.','.kkbbbbbbbbcckk.','..kkcccccccckk..','....kkkkkkkk....'],
   dict(k='#20242e',d='#8a5c30',g='#c4d4d8c0',w='#f2fbfcd8',a='#a8f07c',b='#54c048',c='#2c8238',e='#dcffc0',h='#8ce468')),
6:(['................','............qw..','...........qwq..','..........qwq...','....kkkkkkpqk...','..kkfffeffpkkk..','.kbfsssfsefibbk.','.kffeffeffeiibk.','.kkfeesseefkkkk.','.kakkkkkkkkaaak.','.kccccccccccccck','.kkkkkkkkkkkkkk.','..kbak....kbak..','..kbak....kbak..','..kbak....kbak..','..kkkk....kkkk..'],
   dict(k='#1d140e',a='#4a3829',b='#6b553d',c='#3f2f22',f='#faecc8',e='#e0c48c',s='#8f7044',q='#c4c0d4',w='#ffffff',p='#7c7890',i='#2a2150')),
8:(['................','.......kk.......','......kyyk......','......kyyk......','.....kywwbk.....','.....ywkkpb.....','....kywkppak....','....yykpqkya....','...kywkqppkak...','...yykkkpqkya...','..kywkkpqkkyak..','..yykkkqkkkkya..','.kyyyyykyyyyyak.','.kbbaaaaaaaaaak.','..kkkkkkkkkkkk..','................'],
   dict(k='#1a0a1c',y='#f0b83c',w='#ffe890',b='#d08c24',a='#a0641c',p='#c060f0',q='#f0c8ff')),
9:(['................','.......kk.......','......kwvk......','......kwvk......','.....kwvvsk.....','.kk..kwvvsk..kk.','kwrk.kwvvsk.kwuk','kwrrkkwvvskkwuuk','.krrrkwvvskwuuzk','.kwrrakvvskuuzk.','..krrakvvskuuzk.','..kkraakskkuzkk.','.kwgkkakskkzkcyk','.kggGkkkkkkkcyYk','..kkkk....kkkkk.','................'],
   dict(k='#1a1424',w='#ffffff',v='#c08cec',s='#7a40b4',r='#f07048',a='#a83020',u='#5cb0f4',z='#2c64b8',g='#6cd070',G='#2e8a3c',c='#fff0a0',y='#f0cc48',Y='#b88a20')),
}
def icons():
    im=Image.new('RGBA',(256,256)); s={0:glow_icon('sun'),1:glow_icon('all'),2:furnace_icon(),7:glow_icon('aura')}
    for k,(rows,pal) in I.items(): s[k]=spr(rows,pal)
    for k,t in s.items(): assert t.size==(16,16),k; im.paste(t,(k%16*16,k//16*16))
    save_image('gui/ss_research',im)

# ---------- the map's background ----------
def nebula():
    n=512; x,y,r,a=grid(n); u,v=x*.5+.5,y*.5+.5; N=[noise((n,n),1,2.5,60+i,16) for i in range(5)]; fine=noise((n,n),4,2.0,71,90)
    u1,v1=u+.07*N[0],v+.07*N[1]; f1=sample(N[2],u1,v1); f2=sample(N[3],u1+.3,v1); fw=sample(fine,u1,v1); dust=np.clip(.5+.32*sample(N[4],u1,v1)+.10*fw,0,1)
    cloud=np.clip(.46+.30*f1+.10*fw,0,1.2); vein=np.clip(1-abs(f2*.9+.10*fw),0,1)**3; e=step(1.38,.25,r)
    V,M_,B=hx('#4a1c8c'),hx('#8c2484'),hx('#28288c'); h=np.clip(.5+.34*f2,0,1)[...,None]; col=V*(1-h)+M_*h; b=np.clip(.35-.4*f1,0,.6)[...,None]; col=col*(1-b)+B*b
    E=hx('#0c0618')+col*((.10+.62*cloud**1.7)*(.30+.70*e)*(1-.55*dust**2))[...,None]+(vein*cloud*e*.10)[...,None]*hx('#d060d0')
    g=np.random.default_rng(6); T=[hx(q) for q in('#ffffff','#d0dcff','#ffe8d8','#ecd0ff')]
    for i in range(900):
        X,Y=g.integers(1,n-1,2); c=T[g.integers(4)]; q=g.random(); s=.75 if i<14 else .30 if i<110 else .10*q+.02; E[Y,X]+=c*s
        if i<14:
            for p,w in((1,.16),(2,.03)):
                for dx,dy in((p,0),(-p,0),(0,p),(0,-p)): E[(Y+dy)%n,(X+dx)%n]+=c*w
        elif i<40:
            for dx,dy in((1,0),(-1,0),(0,1),(0,-1)): E[(Y+dy)%n,(X+dx)%n]+=c*.035
    q=np.rint(srgb(E)*255)/255; im=Image.fromarray(np.rint(q*255).astype(np.uint8),'RGB').resize((1024,1024),0); lit(im).save(OUT/'gui/gui_researchback.png',optimize=True)
def lit(im):
    """A warm glow behind the middle of the cloud, dark towards the rim."""
    a=np.asarray(im).astype(float)/255; y,x=np.mgrid[:1024,:1024]; r=np.hypot((x-430)/430,(y-470)/400); g=np.exp(-r**2*1.15)[...,None]; v=np.clip(1.25-np.hypot((x-512)/620,(y-512)/620)**3,.35,1)[...,None]
    L=a.mean(-1,keepdims=True); b=a*(1.3+.55*g)+g*L**.8*np.array([.26,.05,.20])+g*np.array([.09,.01,.08]); b=1-(1-np.clip(b*v,0,1))**1.08; return Image.fromarray((b*255).round().astype('uint8'))

# ---------- the book ----------
def book():
    s=2; H,W=362*s,512*s; Y,X=np.mgrid[:H,:W]; X=(X+.5)/s; Y=(Y+.5)/s; o=np.zeros((H,W,4))
    N=noise((1024,1024),2,2.0,81)[:H,:W]; F=noise((1024,1024),20,1.0,82)[:H,:W]; S_=noise((1024,1024),1,2.4,83,12)[:H,:W]
    def rr(x0,y0,x1,y1,r): qx=np.abs(X-(x0+x1)/2)-(x1-x0)/2+r; qy=np.abs(Y-(y0+y1)/2)-(y1-y0)/2+r; return np.hypot(np.maximum(qx,0),np.maximum(qy,0))+np.minimum(np.maximum(qx,qy),0)-r
    def lay(c,a): a=np.clip(a,0,1); A=a+o[...,3]*(1-a); o[...,:3]=(c*a[...,None]+o[...,:3]*(o[...,3]*(1-a))[...,None])/np.maximum(A,1e-6)[...,None]; o[...,3]=A
    aa=lambda d:np.clip(.5-d*s,0,1)
    lay(rgb('#0a0408'),.62*step(9,-6,rr(8,9,504,355,10)))
    c=rr(6,4,506,353,8); d=np.abs(X-256)
    leather=rgb('#5a1a1e')*(1+.10*F+.06*N)[...,None]; wear=np.clip(step(-3.4,-.4,c)*(.55+.35*N),0,1)[...,None]; leather=leather*(1-.55*wear)+rgb('#9a5648')*.55*wear
    leather=leather*(1-.35*step(300,520,X+Y*.9))[...,None]*(1-.55*step(-1.3,0,c))[...,None]*(1-.5*step(-5.2,-8,c))[...,None]; leather=np.where((d<13)[...,None],leather*.62,leather); lay(leather,aa(c))
    # corners of dull iron
    for cx,cy in((6,4),(506,4),(6,353),(506,353)):
        t=np.abs(X-cx)+np.abs(Y-cy); m=aa(np.maximum(c+.4,t-25)); k=rgb('#4a4658')*(1.18-.35*step(0,24,t)+.05*F)[...,None]; k=np.where((np.abs(t-23.6)<.9)[...,None],rgb('#221e2c'),k); lay(k,m)
    dip=lambda k:k*np.exp(-d/16)+k*.35*np.exp(-d/52)
    top,bot=11.5+dip(4.5),344.5+dip(4.5)-1
    # page block: many leaves
    for i in range(7,0,-1):
        x0,x1=20-i*1.15,492+i*1.15; q=np.maximum(np.maximum(x0-X,X-x1),np.maximum(top+.2-Y,Y-(bot+i*.62))); k=(rgb('#d9c69c') if i%2 else rgb('#8f754c'))*(1+.06*N)[...,None]; lay(k*(1-.05*i),aa(q))
    q=np.maximum(np.maximum(20-X,X-492),np.maximum(top-Y,Y-bot)); edge=-q
    paper=rgb('#efe4ca')*np.ones((H,W,1)); st=np.clip(.5+.5*S_,0,1)*.055+.012*np.clip(F,-2,2); rim=np.exp(-np.maximum(edge,0)/9)*.17+np.exp(-np.maximum(edge,0)/2)*.12
    g=np.random.default_rng(12)
    for bx,by,br in((58,322,20),(462,44,15),(448,318,26),(38,60,11)): # old ring stains, faint
        b=np.hypot(X-bx,Y-by)+1.6*N; st=st+.045*np.exp(-((b-br)/1.5)**2)+.018*step(br,br-4,b)
    paper=paper*(1-st-rim)[...,None]+(st+rim)[...,None]*rgb('#a87c44')*.62
    fold=.50*np.exp(-d/3.6)+.17*np.exp(-d/15)+.05*np.exp(-d/45); light_=.030*np.exp(-((d-34)/20)**2); sh=1-fold*np.where(X>256,.82,1.)+light_; paper=paper*np.array([1,1,1])*sh[...,None]
    lay(paper,aa(q)); lay(rgb('#2a1610'),np.exp(-(d/.8)**2)*.75*aa(q))
    a=down(o,s); out=np.zeros((512,512,4)); out[:362]=a
    # arrows and the dividing line, ink
    I_=Ink(24,16,.95,'#6a1420'); I_.path([(20,13),(18.5,6.5),(12,4.6),(5.5,8.2)],.95,smooth=True); I_.path([(10,2.4),(3.6,8.8),(11.6,12.2)],.95); I_.path([(4.6,8.6),(10.6,10.4)],.7); I_.path([(20.4,13.2),(18.8,14.2)],.7); ar=I_.done(.97)
    out[368:384,:24]=ar; out[368:384,24:48]=ar[:,::-1]
    I_=Ink(192,8,.8,'#4a2c24',5); I_.path([(6,4),(50,3.8),(82,4)],.72); I_.path([(186,4),(140,4.2),(110,4)],.72)
    for x,r_ in((88,1.1),(96,1.75),(104,1.1)): I_.dot(x,4,r_)
    for x in(4,188): I_.dot(x,4,.9)
    out[368:376,48:240]=I_.done(.9)
    im=img(out); im.save(OUT/'gui/gui_researchbook.png',optimize=True)

# ---------- ink ----------
class Ink:
    """A pen: lines that tremble a little and press unevenly."""
    def __init__(s,w,h,strength,col='#38343c',seed=1): s.w,s.h,s.k,s.c,s.S=w,h,strength,col,6; s.a=np.zeros((h*6,w*6)); s.g=np.random.default_rng(seed)
    def _stamp(s,x,y,r,v):
        S=s.S; x0,x1=int((x-r-1)*S),int((x+r+1)*S)+1; y0,y1=int((y-r-1)*S),int((y+r+1)*S)+1; x0,y0=max(x0,0),max(y0,0); x1,y1=min(x1,s.w*S),min(y1,s.h*S)
        if x0>=x1 or y0>=y1: return
        Y,X=np.mgrid[y0:y1,x0:x1]; d=np.hypot((X+.5)/S-x,(Y+.5)/S-y); s.a[y0:y1,x0:x1]=np.maximum(s.a[y0:y1,x0:x1],np.clip((r-d)*S/2+.5,0,1)*v)
    def path(s,p,v=1.,r=.62,wob=.28,smooth=False,close=False):
        p=np.array(p,float)
        if close: p=np.vstack([p,p[:1]])
        if smooth:
            q=[]; P=np.vstack([2*p[0]-p[1],p,2*p[-1]-p[-2]])
            if close: P[0]=p[-2]; P[-1]=p[1]
            for i in range(1,len(P)-2):
                for t in np.linspace(0,1,14,endpoint=False): a,b,c,d=P[i-1:i+3]; q.append(.5*(2*b+(c-a)*t+(2*a-5*b+4*c-d)*t*t+(3*b-a-3*c+d)*t**3))
            p=np.array(q+[p[-1]])
        l=np.r_[0,np.cumsum(np.hypot(*np.diff(p,axis=0).T))]; n=max(2,int(l[-1]*3)); t=np.linspace(0,l[-1],n); X=np.interp(t,l,p[:,0]); Y=np.interp(t,l,p[:,1]); m=max(3,int(l[-1]/9)+2); K=np.linspace(0,l[-1],m)
        ox,oy=(np.interp(t,K,s.g.normal(0,wob,m)) for _ in range(2)); pr=np.interp(t,K,s.g.uniform(.72,1.,m)); en=np.clip(np.minimum(t,l[-1]-t)/2,.55,1) if not close else 1
        for x,y,q in zip(X+ox,Y+oy,pr*en): s._stamp(x,y,r*(.75+.35*q),v*q)
    def dot(s,x,y,r,v=1.): s._stamp(x,y,r,v)
    def circle(s,x,y,r,v=1.,w=.62,wob=.3,ry=None,a0=0,a1=TAU):
        n=max(14,int(r*4)); t=np.linspace(a0,a1,n); s.path(np.c_[x+r*np.cos(t),y+(ry or r)*np.sin(t)],v,w,wob)
    def rune(s,k,x,y,h,v=1.,r=.55,m=None):
        """Rune k of our alphabet, h pixels high about x,y; m lays it into a slanted plane."""
        ls,ds=RUNES[k%16].split(';'); f=h/4; P=lambda c:((int(c[0])-2)*f*.85,(int(c[1])-2)*f); m=m or(lambda u,w:(u,w)); Q=lambda c:(lambda e:(x+e[0],y+e[1]))(m(*P(c)))
        for l in ls.split(): a,b=l.split('>'); s.path([Q(a),Q(b)],v,r,.12)
        for c in ds.split(): s.dot(*Q(c),r*1.25,v)
    def hatch(s,x0,y0,x1,y1,n,dx,v=.45):
        for i in range(n): t=(i+.5)/n; x=x0+(x1-x0)*t; y=y0+(y1-y0)*t; s.path([(x,y),(x+dx,y-dx)],v,.42,.15)
    def done(s,top=None):
        S=s.S; a=s.a.reshape(s.h,S,s.w,S).mean((1,3)); a=np.clip(a*1.12,0,1)*(top if top else 1); return np.dstack([np.broadcast_to(rgb(s.c),a.shape+(3,)),a])
def overlay():
    p=Ink(512,256,1,seed=8)
    # result frame, shared by all recipe pages: 40,6 32x32, the item at 48,14 16x16
    cx,cy=56,22; p.circle(cx,cy,14.6,.95); p.circle(cx,cy,12.4,.6,.45)
    for i in range(4): b=i*TAU/4; p.path([(cx+np.cos(b)*11.9,cy+np.sin(b)*11.9),(cx+np.cos(b)*15.2,cy+np.sin(b)*15.2)],1,.8,.05)
    for i in range(8): b=(i+.5)*TAU/8; p.dot(cx+np.cos(b)*13.5,cy+np.sin(b)*13.5,.75,.8)
    # crucible: 0,6 112x128, aspects within x 26..88, y 52..112
    for x,l in((40,9),(56,8),(72,9)): p.path([(x,52),(x+2.2,49),(x-2,46-(x==56)),(x+1.2,43)],.62,.5,.2,True)
    p.path([(51.5,44),(56,39.6),(60.5,44)],.85,.6,.15)
    p.circle(56,57,46,1,.7,.35,6.5); p.circle(56,57.6,41,.7,.5,.3,4.6)
    p.path([(10,57),(11.2,63),(14,66),(9.5,77),(9,90),(13,105),(24,117),(40,122.5),(56,123.6),(72,122.5),(88,117),(99,105),(103,90),(102.5,77),(98,66),(100.8,63),(102,57)],1,.72,.35,True)
    p.path([(14.4,66.4),(30,71),(56,72.6),(82,71),(97.6,66.4)],.5,.45,.25,True)
    for x,k in((28,-1),(84,1)): p.path([(x-4,119),(x-5+k*2,129),(x-1+k*3,131.5),(x+3+k*2,129),(x+5,118)],.95,.62,.2)
    p.path([(9.4,79),(4,78),(2.6,84),(5,90),(9.4,90)],.85,.6,.2,True); p.path([(102.6,79),(108,78),(109.4,84),(107,90),(102.6,90)],.85,.6,.2,True)
    p.hatch(86,113,99,98,6,5,.5); p.hatch(90,117,101,103,4,4,.35)
    for x,y in((41,132),(50,133),(62,133),(71,132)): p.path([(x-2.4,y),(x-1.8,y-3),(x,y-6.5),(x+1.8,y-3),(x+2.2,y)],.6,.5,.15,True)
    vis(p,82,10.5,4.6)
    # plain grid 120,30 104x104: items 16 wide at 12,44,76
    for i in range(4):
        q=4+i*32; e=1 if i in(0,3) else .75; p.path([(120+q,31.5),(120+q,132.5)],e,.62,.35); p.path([(121.5,30+q),(222.5,30+q)],e,.62,.35)
    # grid with runes 224,30 104x104, and below it a tray for the aspects 224..336 x 134..158
    X0,Y0=224,30
    for i in range(3):
        for j in range(3):
            x,y=X0+20+32*i,Y0+20+32*j; p.path([(x-11,y-11),(x+11,y-11),(x+11,y+11),(x-11,y+11)],.95,.6,.25,close=True)
            if i<2: p.path([(x+11.5,y),(x+20.5,y)],.55,.5,.1); p.dot(x+16,y,1.2,.8)
            if j<2: p.path([(x,y+11.5),(x,y+20.5)],.55,.5,.1); p.dot(x,y+16,1.2,.8)
    k=0
    for i in range(5):
        for x,y in((20+16*i,4.6),(20+16*i,99.4),(4.6,20+16*i),(99.4,20+16*i)): p.rune(k*5+i,X0+x,Y0+y,5.6,.95,.48); k+=1
    for x in(5,99):
        for y in(5,99): p.circle(X0+x,Y0+y,2.6,.9,.55,.1); p.dot(X0+x,Y0+y,.8,.9)
    for i in range(2):
        for j in range(2): x,y=X0+36+32*i,Y0+36+32*j; p.path([(x-2.2,y),(x,y-2.2),(x+2.2,y),(x,y+2.2)],.6,.5,.05,close=True)
    p.path([(227.5,141),(226.6,150),(229,156.6),(240,157),(280,157.2),(320,157),(331,156.6),(333.4,150),(332.5,141)],.85,.55,.2,True); p.path([(226,140.5),(229,140)],.8); p.path([(331,140),(334,140.5)],.8)
    # wand sign 136,152 24x24; the amount is written over its lower right
    x,y=136,152; p.path([(x+3.2,y+20.8),(x+15.2,y+8.8)],1,1.05,.1); p.path([(x+2.2,y+19.4),(x+14,y+7.6)],.5,.4,.1); p.circle(x+3.2,y+20.6,1.7,.9,.55,.05); p.path([(x+7.2,y+14.4),(x+9.8,y+17)],.9,.55,.05); vis(p,x+18,y+6,4.6)
    # posts between the storeys 160,152 4x60
    for i in range(10): p.path([(160.75,152.6+i*6),(160.75,156+i*6)],1,.62,.06)
    # floor in perspective 0,144 128x88: the middle block stands on 64,56
    C=lambda u,v:(64+(u-v)*16,144+56+(u+v)*8)
    for i in range(4):
        q=-1.5+i; e=.95 if i in(0,3) else .7; p.path([C(q,-1.5),C(q,1.5)],e,.6,.25); p.path([C(-1.5,q),C(1.5,q)],e,.6,.25)
    p.path([C(-1.97,-1.97),C(1.97,-1.97),C(1.97,1.97),C(-1.97,1.97)],.8,.55,.2,close=True)
    P=lambda u,v:((u-v)*.5,(u+v)*.25)
    # runes lie flat in the rim of the floor
    for i in range(6):
        t=-1.45+i*.58
        for n_,(u,v) in enumerate(((t,-1.735),(t,1.735),(-1.735,t),(1.735,t))): p.rune(i*4+n_*3+1,*C(u,v),6.6,.9,.45,lambda a,b:(a-b,(a+b)*.5))
    # ornament 337..475 x 0..137 and a golem 134..158 x 180..240: free drawings
    x,y=406,68.5; p.circle(x,y,65,.9,.62,.3); p.circle(x,y,62.6,.5,.42,.25); p.circle(x,y,49,.85,.6,.3); p.circle(x,y,20,.85,.6,.2); p.circle(x,y,17.6,.5,.42,.2)
    for i in range(16): b=i*TAU/16-TAU/4; p.rune(i,x+np.cos(b)*55.8,y+np.sin(b)*55.8,8.4,.95,.55)
    T=[(x+np.cos(i*TAU/7-TAU/4)*48.6,y+np.sin(i*TAU/7-TAU/4)*48.6) for i in range(7)]
    for i in range(7): p.path([T[i],T[(i+3)%7]],.6,.5,.25); p.circle(*T[i],3.2,.9,.55,.1)
    vis(p,x,y,11)
    x=146; p.path([(x-5,183),(x+5,183),(x+5.4,192),(x-5.4,192)],1,.6,.2,close=True); p.dot(x-2.2,187.5,.95); p.dot(x+2.2,187.5,.95); p.path([(x-8.6,194),(x+8.6,194),(x+7,213),(x-7,213)],1,.6,.2,close=True)
    for k in(-1,1): p.path([(x+k*9,195),(x+k*11.4,197),(x+k*11.2,217),(x+k*8,217.4),(x+k*8.1,206)],.95,.58,.2); p.path([(x+k*1.2,214),(x+k*1.4,235),(x+k*6.4,235),(x+k*6.2,214)],.95,.58,.2)
    p.rune(7,x,203.5,8,.9,.55)
    a=p.done(.50); out=np.zeros((512,512,4)); out[:256]=a; img(out).save(OUT/'gui/gui_researchbook_overlay.png',optimize=True)
def vis(p,x,y,r):
    """The mark of vis: a small four-pointed star."""
    q=[]
    for i in range(8): b=i*TAU/8-TAU/4; l=r if i%2==0 else r*.30; q.append((x+np.cos(b)*l,y+np.sin(b)*l))
    p.path(q,1,.55,.08,close=True); p.dot(x,y,.7,.8)

# ---------- parchment ----------
def parchment():
    n=256; Y,X=np.mgrid[:n,:n]; g=np.random.default_rng(23)
    def side(k):
        z=np.zeros(n)
        for f,a in((3,2.0),(7,1.5),(17,1.1),(43,.8)): K=np.linspace(0,n-1,f+1); z+=np.interp(np.arange(n),K,g.normal(0,a,f+1))
        z=np.clip(z+5.5,1.5,11)
        for _ in range(3): c=g.integers(34,222); w=g.integers(3,8); d=g.integers(5,11); z=np.maximum(z,z*.4+d*np.clip(1-abs(np.arange(n)-c-g.normal())/w,0,1)+3)
        return np.rint(z)
    L,R,T,B=(side(i) for i in range(4)); e=np.minimum(np.minimum(X-L[Y],n-1-R[Y]-X),np.minimum(Y-T[X],n-1-B[X]-Y))
    c=[(X+Y),(n-1-X+Y),(X+n-1-Y),(2*n-2-X-Y)]; e=np.minimum(e,np.minimum.reduce([c[0]*.7+99,c[1]*.7-7,c[2]*.7-6,c[3]*.7+99])); e=np.floor(e)
    N=noise((n,n),1,2.0,91,20); F=noise((n,n),12,.7,92); G=noise((n,n),3,1.6,93); fib=noise((n,n),6,1.0,94); 
    v=.80+.030*N+.012*F+.010*fib-.36*np.exp(-np.maximum(e,0)/4.0)-.17*np.exp(-np.maximum(e,0)/17)*(1+.35*G)
    for bx,by,br in((196,214,19),(48,206,13),(212,44,12)): b=np.hypot(X-bx,Y-by)+1.4*G; v-=.040*np.exp(-((b-br)/1.6)**2)+.016*(b<br)
    for x0,y0,x1,y1 in((0,128,255,125),(127,0,130,255)): # the folds of old letters
        d=(Y-(y0+(y1-y0)*X/255)) if y0 else (X-(x0+(x1-x0)*Y/255)); v+=.020*np.exp(-((d+1)/1.1)**2)-.034*np.exp(-((d-.6)/1.0)**2)
    inn=lambda dx,dy:np.roll(np.roll(e,dy,0),dx,1); lit=(e>=1)&(e<3)&((inn(1,0)<1)|(inn(0,1)<1)); sh=(e>=1)&(e<3)&((inn(-1,0)<1)|(inn(0,-1)<1)); v=np.where(lit,v+.24,v); v=np.where(sh,v-.05,v)
    # two rolled corners
    e0=np.floor(np.minimum(np.minimum(X-L[Y],n-1-R[Y]-X),np.minimum(Y-T[X],n-1-B[X]-Y)))
    for (sx,sy,k) in((1,1,54),(0,0,46)):
        u=(n-1-X if sx else X); w=(n-1-Y if sy else Y); q=(u+w)*.7071; d=k*.7071-q+.9*np.sin((u-w)*.11+1); t=d/9.
        v=np.where((d<=0)&(d>-8)&(e>0),v-.24*np.clip(1+d/8,0,1)**1.5,v); roll=(d>0)&(d<9)&(e0>=-1-3*np.sin(np.pi*np.clip(t,0,1))); v=np.where(roll,.56+.32*np.sin(np.pi*np.clip(t*.85+.10,0,1))+.012*F,v)
        ends=roll&(e0<1); v=np.where(ends,.34+.25*(np.abs(t-.5)<.2),v); v=np.where(roll&((d<1.2)|(d>7.9)),.30,v); e=np.where((d>0)&~roll,-9,np.where(roll,2,e))
    e=np.where((e>=0)&(e<1),0,e); ramp=np.array([rgb(h) for h in('#4a3014','#6e4a20','#966a32','#bd9450','#d6b36e','#e2c484','#ecd49a','#f6e6b8')]); pos=[.0,.28,.45,.60,.70,.77,.84,1.]
    v=np.where(e<1,.22,v); v=np.rint(np.clip(v,0,1)*44)/44; C=np.stack([np.interp(v,pos,ramp[:,i]) for i in range(3)],-1); a=np.dstack([C,(e>=0)*1.])
    im=img(a); k=np.asarray(im).copy(); k[k[...,3]==0]=0; im=Image.fromarray(k,'RGBA')
    for q in('gui/parchment','block/research_parchment'): im.save(OUT/f'{q}.png',optimize=True)

# ---------- HUD ----------
GP=dict(k='#2a1a08',h='#e8c468',m='#b88838',d='#7c5820',n='#4a3414')
def plain(t):
    """An additive glow for a sheet that is blended plainly: its light becomes its cover."""
    a=np.asarray(t.convert('RGBA'))/255.; m=a[...,:3].max(-1); q=a[...,3]*m; c=a[...,:3]/np.maximum(m,1e-6)[...,None]; q=np.where(q<.045,0,q); c[q==0]=0; return img(np.dstack([c,q]))
def hud():
    im=Image.new('RGBA',(256,256)); g=np.random.default_rng(15)
    for i in range(16): im.paste(plain(Image.open(OUT/f'particle/bore_sparkle_{i}.png')),(i%8*32,96+i//8*32))
    up=['...kk...','..kwgk..','.kwgggk.','kwggggdk','kkkggkkk','..kgdk..','..kgdk..','..kkkk..']
    im.paste(spr(up,dict(k='#0c3010',w='#d0ffb8',g='#58d850',d='#2c9c34')),(208,0)); im.paste(spr(up[::-1],dict(k='#3a0808',w='#ff9c84',g='#f04838',d='#b02420')),(216,0))
    # fill of the upright gauge 224,0 8x48: only its lower part is shown
    ro=[.55,.95,1.25,1.05,.92,.80,.66,.46]; N=noise((48,48),2,1.4,17); f=np.zeros((48,8,4))
    for y in range(48):
        for x in range(8): t=y/47; w=x+1.6*np.sin(y*.42); c=rgb('#b45cf0')*(1-t)+rgb('#6424b8')*t; s=ro[x]*(1+.09*np.rint(np.clip(N[y,x*3],-1.5,1.5))); f[y,x]=np.r_[np.clip(np.rint(c*s*20)/20,0,1),1]
    for x,y in((2,6),(5,13),(3,21),(5,29),(2,36),(4,43)): f[y,x,:3]=rgb('#ecc8ff'); f[y+1,x,:3]=rgb('#c48cf4')
    im.paste(img(f),(224,0))
    # its glass 240,0 10x56, laid over the fill; the mark in the middle is the node's own level
    cap=['..kkkkkk..','.khhhmmdk.','khhmmmmddk','kmmmdddddk']; o=Image.new('RGBA',(10,56)); d=o.load(); G='#dcd4f0'
    for y in range(4,52):
        for x in range(10):
            if x in(0,9): c=_h('#1c1428f0') if y%1==0 else 0
            elif x==1: c=_h(G+'78')
            elif x==2: c=_h(G+('90' if 7<y<30 or 34<y<38 else '28'))
            elif x==8: c=_h('#0c041858')
            else: c=_h('#1a0c2c38')
            d[x,y]=c
    for x in range(1,9): d[x,4]=_h('#0c04187c'); d[x,51]=_h('#0c041860')
    for x in(0,1,8,9): d[x,27]=_h(GP['h']); d[x,28]=_h(GP['d'])
    c=spr(cap,GP); o.paste(c,(0,0)); o.paste(spr(['knnnnnnnnk','kmmmmddddk','.kmmmdddk.','..kkkkkk..'],GP),(0,52)); im.paste(o,(240,0))
    # bar of the wand: full 0,248 80x8 and empty 0,240 80x8, cut at any place
    L=['.kkk','khhk','khmk','kmmk','kmmk','kmdk','kddk','.kkk']
    for full,Y in((1,248),(0,240)):
        o=Image.new('RGBA',(80,8)); d=o.load()
        rows=['#1c1428','#d09cff','#a458e8','#8c40d4','#7830c0','#6424a4','#4c1880','#1c1428'] if full else ['#1c1428e0','#6a607ca0','#2c223ca8','#1c1430a8','#1c1430a8','#1c1430a8','#3a3050a8','#1c1428e0']
        for x in range(4,76):
            for y in range(8): d[x,y]=_h(rows[y])
            if full:
                if (x*7)%23<5: d[x,1]=_h('#ecccff')
                if (x*5)%17<4: d[x,3]=_h('#9c50e4')
                if (x*11)%29<6: d[x,5]=_h('#7430b8')
            elif 8<x<30 or 34<x<38: d[x,1]=_h('#b8aeccb0')
        e=spr(L,GP); o.paste(e,(0,0)); o.paste(e.transpose(0),(76,0)); im.paste(o,(0,Y))
    # flux rising: 14 frames of shards 16x16 at 0,32
    S=10; y,x=np.mgrid[:16*S,:16*S]; x=(x+.5)/S-8; y=(y+.5)/S-8; sh=[(g.random(),i*TAU*2/7+.5+g.normal()*.15,g.uniform(3.2,5.2),g.uniform(2.8,4.2),g.uniform(.72,1.0)) for i in range(7)]; Z=np.zeros((16,224,4))
    for f in range(14):
        v=np.zeros((160,160)); q=np.zeros((160,160))
        for ph,b,ds,l,w in sh:
            t=(f/14+ph)%1; k=np.sin(np.pi*t)**.7; r=1.0+ds*t; X=x-np.cos(b)*r; Y_=y-np.sin(b)*r; a=X*np.cos(b)+Y_*np.sin(b); c=-X*np.sin(b)+Y_*np.cos(b); m=np.abs(a)/(l*k+.01)+np.abs(c)/(w*k+.01); on=m<1; v[on]=np.maximum(v[on],.45+.55*(1-t)); q[on]=np.where(c[on]>0,.72,1)
        r=np.hypot(x,y); pul=.8+.35*np.sin(TAU*f/14*2); star_=np.abs(x)**.6+np.abs(y)**.6<(2.5*pul)**.6*1.15; v[star_]=1.05; q[star_]=1
        A=(v>0)*1.; t=np.clip(v*q,0,1)[...,None]; C=np.where(t<.6,rgb('#6a3cd0')*(1-t/.6)+rgb('#5c9cf8')*t/.6,rgb('#5c9cf8')*(1-(t-.6)/.4)+rgb('#f4fcff')*(t-.6)/.4); z=down(np.dstack([C,A]),S); glow=np.exp(-(np.hypot(*np.mgrid[-7.5:8,-7.5:8])/4.2)**2)*.30
        a=np.maximum(np.where(z[...,3]>.30,np.clip(z[...,3]*1.4,.6,1),0),0); g_=(a==0)&(glow>.06); z[...,3]=a; z[g_]=np.c_[np.tile(rgb('#8a6cf8'),(g_.sum(),1)),glow[g_]]; Z[:,f*16:f*16+16]=z
    im.paste(img(Z),(0,32)); save_image('gui/hud_particles',im)


if __name__ == "__main__":
    for draw in (frame, icons, nebula, book, overlay, parchment, hud):
        draw()
