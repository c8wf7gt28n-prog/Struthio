"""Pidgin as a sprite of the 90s arcade: the painted bird, posed in depth, in hard
pixels and ramps of a few colors.

The painting gives each part its light and its material. The wings are carried out
along a bent arm in three dimensions, in the order of Eadweard Muybridge's
photographs of a pigeon flying (Animal Locomotion, plate 756, 1887)."""
import math, pathlib
from dataclasses import dataclass, replace
import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage as ndi

ART=pathlib.Path(__file__).parents[2]/'assets/art/birds/parts0.webp'
H=lambda s:[tuple(int(x[i:i+2],16) for i in (0,2,4)) for x in s.split()]
# Dark to light. Shadows lean violet, lights lean warm.
RAMP=dict(
 grey =H('2e2850 514c74 7a7898 a9a9c0 d6d6e0 ffffff'),
 wing =H('3a2a4a 66506a 927a80 c0a294 e4caac fff0d4'),
 cream=H('745068 b08884 dcbc9c f6e2c0 fffaec'),
 blue =H('0c1660 1034ac 1c58e4 4a8eff 9accff'),
 gold =H('8a4410 d88610 ffc828 fff08a'),
 foot =H('741c14 c44410 f67420 ffb058'),
 bill =H('a04a10 f09018 ffc030 ffe88c'),
 teal =H('0c4064 10869a 24ccae 98fad0'),
 plum =H('3e1468 742aa4 b454d4 e8a0f4'),
 mouth=H('4e0a20 8e1830 e0485a ff8c8c'),
 iris =H('5a2410 b0560e f09a24'),
 white=H('b8b8d8 ffffff ffffff'),
 black=H('140c24 140c24 342a50'),
)
NAMES=list(RAMP); ID={n:i for i,n in enumerate(NAMES)}
INK=(20,12,42)
# the painted brightness at which each tone of a ramp begins
STEPS=dict(grey=(.20,.34,.48,.64,.84),wing=(.20,.33,.46,.62,.80),cream=(.38,.56,.72,.88),blue=(.16,.26,.37,.55),
 gold=(.38,.60,.82),foot=(.24,.40,.60),bill=(.42,.62,.80),teal=(.34,.52,.72),plum=(.24,.38,.58),
 mouth=(.14,.26,.50),iris=(.22,.42),white=(.55,.7),black=(.3,.5))

def smooth(x): x=min(1,max(0,x)); return x*x*(3-2*x)
def mix(a,b,t): return a+(b-a)*t
def inside(shape,*polys):
    im=Image.new('L',(shape[1],shape[0])); d=ImageDraw.Draw(im)
    for p in polys: d.polygon(p,fill=255)
    return np.asarray(im)>0
def ellipse(shape,cx,cy,rx,ry,a=0):
    y,x=np.mgrid[:shape[0],:shape[1]]; x=x-cx; y=y-cy; c,s=math.cos(a),math.sin(a)
    return ((x*c+y*s)/rx)**2+((-x*s+y*c)/ry)**2<1

def hsv(a):
    mx,mn=a.max(-1),a.min(-1); d=np.maximum(mx-mn,1e-6); r,g,b=a[...,0],a[...,1],a[...,2]
    h=np.where(mx==r,((g-b)/d)%6,np.where(mx==g,(b-r)/d+2,(r-g)/d+4))*60
    return h,(mx-mn)/np.maximum(mx,1e-6),mx

@dataclass
class Plate:
    """A painted piece as materials and light."""
    mat: np.ndarray; lum: np.ndarray; on: np.ndarray

def unit(v): return v/np.linalg.norm(v,axis=-1,keepdims=True)
ROOT,SPAN=np.array([306.,214.]),unit(np.array([196.,-205.]))
def plates():
    full=np.asarray(Image.open(ART).convert('RGBA'),float)/255
    a=full[40:290,0:250]; rgb,on=a[...,:3],a[...,3]>.5
    h,s,v=hsv(rgb); lum=(rgb@[.3,.55,.15]); S=lum.shape; m=np.full(S,ID['grey'])
    yy,xx=np.mgrid[:S[0],:S[1]]
    belly=inside(S,[(0,138),(50,135),(60,160),(120,150),(150,160),(215,120),(250,250),(0,250)])
    m[belly]=ID['cream']
    shoulder=inside(S,[(40,140),(70,90),(104,88),(108,110),(70,150),(48,150)]); m[shoulder]=ID['wing']
    vest=inside(S,[(30,145),(80,78),(122,90),(124,190),(150,178),(215,115),(216,140),(185,205),(130,245),(90,236),(80,218)])&~shoulder
    blue=(h>200)&(h<245)&(s>.55)
    m[vest&blue]=ID['blue']
    neck=inside(S,[(105,90),(128,45),(160,60),(190,112),(215,118),(208,135),(168,172),(135,178),(118,165)])
    m[neck&(h>150)&(h<212)&(s>.26)&~(vest&blue)]=ID['teal']; m[neck&(h>=245)&(h<330)&(s>.2)]=ID['plum']
    gold=(h>32)&(h<62)&(s>.62)&(v>.45)
    m[gold&inside(S,[(36,150),(80,76),(112,80),(112,120),(60,160)])]=ID['gold']
    m[gold&inside(S,[(200,118),(216,120),(206,170),(160,222),(150,220),(190,170)])]=ID['gold']
    # the emblem and the name tag
    spark=ellipse(S,130,221,19,14); m[spark]=ID['blue']; lum[spark]=.29
    tag=inside(S,[(136,202),(142,193),(172,203),(164,214)]); m[tag]=ID['white']; lum[tag]=.9
    # the face, drawn bolder than it is painted so that it reads small
    face=inside(S,[(178,62),(205,54),(222,66),(222,86),(206,108),(190,106),(180,80)])
    m[face&(h<55)&(s>.5)]=ID['bill']; m[face&((h<20)|(h>335))&(s>.45)]=ID['mouth']; m[face&(v<.3)]=ID['mouth']
    brow=inside(S,[(150,40),(163,22),(184,14),(200,16),(202,21),(184,20),(168,27),(157,44)])|inside(S,[(238,42),(244,37),(249,46),(247,54),(243,46)])
    for cx,cy,rx,ry,ix,iy,ir in ((176,43,19,18.5,179,47,12.5),(234,69,9.5,18,231,71,9.5)):
        w=ellipse(S,cx,cy,rx,ry); rim=ellipse(S,cx,cy,rx+3,ry+3)&~w; m[rim&on]=ID['grey']; lum[rim]=.1
        m[w]=ID['white']; lum[w]=.9
        i=ellipse(S,ix,iy,ir,ir*1.05)&w; m[i]=ID['iris']; lum[i]=np.where(yy[i]>iy+2,.5,.3)
        p=ellipse(S,ix+1,iy,ir*.66,ir*.72)&w; m[p]=ID['black']; lum[p]=.1
        g=ellipse(S,ix-ir*.25,iy-ir*.42,ir*.36,ir*.36)&w; m[g]=ID['white']; lum[g]=.95
    m[brow]=ID['black']; lum[brow]=.1; on=on|brow
    # the head with its collar moves on the body: cut along the collar's lower edge
    skull=inside(S,[(104,84),(112,60),(130,30),(160,5),(205,0),(250,20),(250,110),(216,122),(200,140),(170,166),(140,172),(126,150),(118,110)])
    def face_of(shut,calm):
        M,L=m.copy(),lum.copy()
        if shut:
            for cx,cy,rx,ry in ((176,43,22,21.5),(234,69,12.5,21)):
                e=ellipse(S,cx,cy,rx,ry); M[e]=ID['grey']; L[e]=.55
                line=e&~ellipse(S,cx,cy-7,rx*1.05,ry*.98)&(yy>cy); M[line]=ID['black']; L[line]=.1
        if calm:
            jaw=inside(S,[(181,64),(222,84),(222,100),(206,112),(188,110),(178,86)]); M[jaw]=ID['grey']; L[jaw]=.72
            for poly,l in (([(182,65),(206,56),(222,68),(219,84),(212,76),(196,78)],.7),([(184,70),(198,79),(213,78),(217,86),(200,89),(188,80)],.5)):
                q=inside(S,poly); M[q]=ID['bill']; L[q]=l
            q=inside(S,[(183,68),(197,76),(213,75),(217,82),(213,79),(197,80),(184,72)]); M[q]=ID['black']; L[q]=.1
        return Plate(M,L,on&skull)
    under=Plate(m.copy(),lum.copy(),on.copy()); gone=inside(S,[(100,70),(160,0),(250,0),(250,118),(214,122),(150,112),(118,100)])
    under.on&=~gone; heads={(s,q):face_of(s,q) for s in (0,1) for q in (0,1)}
    w=full[0:272,268:512]; wr=w[...,:3]; wh,ws,wv=hsv(wr); wl=wr@[.3,.55,.15]
    wing=Plate(np.full(wl.shape,ID['wing']),np.clip((wl-ndi.gaussian_filter(wl,9))*1.5+ndi.gaussian_filter(wl,9)*.9,0,1),w[...,3]>.5)
    x,y=np.meshgrid(np.arange(wl.shape[1])+268,np.arange(wl.shape[0]))
    wing.on&=~((ws>.7)&(wh>40)&(wh<62)&(x<332)&(y>160))           # the trim painted along its root
    X,Y=x-ROOT[0],y-ROOT[1]; ws_,wc=X*SPAN[0]+Y*SPAN[1],-X*SPAN[1]+Y*SPAN[0]
    wing.lum=np.clip((wing.lum-.5)*1.25+.53,0,1)
    for at in (34,58):
        bar=(abs(wc-at-8*np.sin(ws_/60))<4.5)&(ws_<118-at*.3)&(ws_>-60); wing.lum[bar]*=.55
    tip=np.clip((ws_-205)/60,0,1); wing.lum*=1-.3*tip
    t=full[290:334,218:278]; tl=t[...,:3]@[.3,.55,.15]; tail=Plate(np.full(tl.shape,ID['wing']),tl,t[...,3]>.5)
    f=full[290:332,283:337]; fl=f[...,:3]@[.3,.55,.15]; foot=Plate(np.full(fl.shape,ID['foot']),np.clip(fl*1.25,0,1),f[...,3]>.5)
    return dict(body=under,head=heads,wing=wing,tail=tail,foot=foot)
ART_=plates()

@dataclass(frozen=True)
class Wing:
    """Angles in degrees: how high and how far forward the arm and the hand point, and how open the hand is."""
    arm: float=0; fore: float=0; hand: float=0; reach: float=0; pitch: float=20; open: float=1; long: float=1; laid: float=0; show: float=.5
@dataclass
class Pose:
    lean: float=40           # the slope of the back on the screen; 40 as painted
    head: float=0            # turned on the neck, up is more
    near: Wing=Wing(); far: Wing=Wing()
    legs: float=0            # 0 trailing, 1 standing
    step: tuple=(0,0,0,0)
    wide: float=1; facing: float=1; lid: float=0; crouch: float=0; tail: float=0
    yaw: float=56; plane: float=None; calm: bool=False

SS=3
class Canvas:
    def __init__(c,k,size=(196,176),mid=(98,92)):
        c.k=k; c.cell=k/SS; c.w,c.h=size[0]*SS,size[1]*SS; c.mid=mid
        c.mat=np.zeros((c.h,c.w),int); c.lum=np.zeros((c.h,c.w)); c.lay=np.zeros((c.h,c.w),int)
    def place(c,plate,M,o,layer,gain=1.,dim=0.):
        """Put a plate down under a 2x2 matrix, its point `o` (x,y) at the matrix's translation."""
        A,t=M; I=np.linalg.inv(A); y,x=np.mgrid[:c.h,:c.w]
        X=(x+.5)*c.cell-c.mid[0]*c.k-t[0]; Y=(y+.5)*c.cell-c.mid[1]*c.k-t[1]
        u=I[0,0]*X+I[0,1]*Y+o[0]; v=I[1,0]*X+I[1,1]*Y+o[1]
        i,j=np.round(v).astype(int),np.round(u).astype(int)
        ok=(i>=0)&(j>=0)&(i<plate.on.shape[0])&(j<plate.on.shape[1]); i,j=np.where(ok,i,0),np.where(ok,j,0)
        ok&=plate.on[i,j]; c.mat[ok]=plate.mat[i,j][ok]; c.lum[ok]=(plate.lum[i,j]*gain-dim)[ok]; c.lay[ok]=layer
    def splat(c,x,y,z,mat,lum,layer):
        i=np.floor((y+c.mid[1]*c.k)/c.cell).astype(int); j=np.floor((x+c.mid[0]*c.k)/c.cell).astype(int)
        ok=(i>=0)&(j>=0)&(i<c.h)&(j<c.w); i,j,z,lum,mat=i[ok],j[ok],z[ok],lum[ok],mat[ok]
        o=np.argsort(z,kind='stable'); i,j,lum,mat=i[o],j[o],lum[o],mat[o]
        on=np.zeros((c.h,c.w),bool); L=np.zeros((c.h,c.w)); M=np.zeros((c.h,c.w),int); on[i,j]=1; L[i,j]=lum; M[i,j]=mat
        shut=ndi.binary_closing(on,iterations=2)&~on
        if shut.any():
            q=ndi.distance_transform_edt(~on,return_distances=False,return_indices=True); L[shut]=L[q[0][shut],q[1][shut]]; M[shut]=M[q[0][shut],q[1][shut]]
            on|=shut
        c.mat[on]=M[on]; c.lum[on]=L[on]; c.lay[on]=layer
    def polygon(c,pts,mat,lum,layer):
        p=[((x+c.mid[0]*c.k)/c.cell,(y+c.mid[1]*c.k)/c.cell) for x,y in pts]; on=inside((c.h,c.w),p)
        c.mat[on]=ID[mat]; c.lum[on]=lum; c.lay[on]=layer

def unit(v): return v/np.linalg.norm(v,axis=-1,keepdims=True)
def spread(c,wing,w,root,lean,yaw,side,layer,size):
    """A wing: each texel of the painting carried out along the bent arm, in depth. `side` is 1 for the near one."""
    g=.5; ys,xs=np.mgrid[0:wing.on.shape[0]-1:g,0:wing.on.shape[1]-1:g]; i,j=np.round(ys).astype(int).ravel(),np.round(xs).astype(int).ravel()
    keep=wing.on[i,j]; xs,ys,i,j=xs.ravel()[keep]+268-ROOT[0],ys.ravel()[keep]-ROOT[1],i[keep],j[keep]
    s=xs*SPAN[0]+ys*SPAN[1]; ch=-xs*SPAN[1]+ys*SPAN[0]
    q=math.radians(yaw); p=math.atan(math.tan(math.radians(lean))*math.cos(q)) if lean<80 else math.radians(lean)
    F=np.array([math.cos(p)*math.cos(q),math.sin(p),math.cos(p)*math.sin(q)])
    O=np.array([-math.sin(q),0,math.cos(q)])*side; U=np.cross(F,np.array([-math.sin(q),0,math.cos(q)])); U=U*np.sign(U[1])
    n=72; S=np.linspace(-60,300,n); t=np.clip((S-70)/110,0,1); t=t*t*(3-2*t)
    el,sw=np.radians(mix(w.arm,w.hand,t)),np.radians(mix(w.fore,w.reach,t))
    d=(np.cos(el)*np.cos(sw))[:,None]*O+(np.cos(el)*np.sin(sw))[:,None]*F+np.sin(el)[:,None]*U
    P=np.cumsum(d,0)*(S[1]-S[0])*w.long; P-=np.array([np.interp(0,S,P[:,a]) for a in range(3)])
    back=-F*(1-w.laid)-U*w.laid; C=unit(back-(d@back)[:,None]*d+1e-4*U); N=np.cross(d,C)
    tw=np.radians(w.pitch)*side; C=C*math.cos(tw)+N*math.sin(tw)
    # A wing seen edge on is a stick: the feathers are always turned some way to the eye, trailing below and behind.
    to=unit(np.array([-.55*math.cos(p),-1+.5*math.sin(p),0])); best=to-(d@to)[:,None]*d
    C=unit(C*(1-w.show)+unit(best+1e-4*C)*w.show)
    at=lambda A:np.stack([np.interp(s,S,A[:,a]) for a in range(3)],-1)
    X=at(P)+at(C)*(ch*mix(1,w.open,np.clip((s-60)/120,0,1)))[:,None]; X*=size
    N=unit(np.cross(at(d),at(C))+1e-6); N*=np.sign(N[:,2:]+1e-6)
    light=N@unit(np.array([-.35,.75,.55])); k=1+X[:,2]/1100
    lum=wing.lum[i,j]*(.80+.34*light)-(0 if side>0 else .05)
    c.splat(root[0]+X[:,0]*k,root[1]-X[:,1]*k,X[:,2],wing.mat[i,j],lum,layer)

def rot(a): a=math.radians(a); return np.array([[math.cos(a),math.sin(a)],[-math.sin(a),math.cos(a)]])
CENTRE=np.array([118.,140.]); NECK=np.array([158.,140.]); NEAR=np.array([90.,110.]); FAR=np.array([196.,140.])

def draw(pose,k=3.4):
    c=Canvas(k); A=ART_; B=rot(pose.lean-40)@np.diag([pose.wide,1]); at=lambda p:B@(np.asarray(p,float)-CENTRE)+[0,pose.crouch]
    plane=pose.lean if pose.plane is None else pose.plane
    spread(c,A['wing'],pose.far,at(FAR),plane,pose.yaw,-1,1,.80)
    T=B@rot(-8+pose.tail)*1.45; c.place(A['tail'],(T,at((24,168))),(52,20),2,.9)
    def leg(hip,foot,layer,dim):
        h,f=np.array(hip),np.array(foot); n=np.array([-(f-h)[1],(f-h)[0]])/max(1,np.linalg.norm(f-h))
        knee=(h+f)/2+np.array([-4,0]); 
        c.polygon([h-n*8,knee-n*5.5,f-n*5,f+n*5,knee+n*5.5,h+n*8],'foot',.5-dim,layer)
        c.polygon([h-n*8,knee-n*5.5,f-n*5,f-n*1,knee-n*1,h-n*2],'foot',.3-dim,layer)
        x,y=f
        for toe,l in (((-18,4),.3),((33,10),.34),((37,3),.5)):
            c.polygon([(x-5,y-7),(x+5,y-7),(x+toe[0],y+toe[1]-5),(x+toe[0]+2,y+toe[1]),(x-3,y+6)],'foot',l-dim,layer)
        c.polygon([(x-5,y-7),(x+6,y-7),(x+35,y-1),(x+33,y+2),(x,y-1)],'foot',.68-dim,layer)
    if pose.legs>.5:
        g=125; s=pose.step
        leg(at((112,222)),(at((112,222))[0]+12+s[2],g-4-s[3]),2,.12); leg(at((72,212)),(at((72,212))[0]+2+s[0],g+2-s[1]),3,0)
    else:
        for o,l,dim in (((66,216),2,.12),((38,202),3,0)):
            c.place(A['foot'],(B@rot(-20+70*pose.legs*2)*1.15,at(o)),(46,8),l,1,dim)
    c.place(A['body'],(B,np.array([0,pose.crouch])),CENTRE,4)
    c.place(A['head'][int(pose.lid>.5),int(pose.calm)],(rot(pose.lean-40+pose.head)@np.diag([pose.wide*pose.facing,1]),at(NECK)),NECK,4)
    spread(c,A['wing'],pose.near,at(NEAR),plane,pose.yaw,1,5,.92)
    return pixels(c)

def pixels(c):
    """One pixel from each block of cells: the material most of it is, in one of that material's tones."""
    h,w=c.h//SS,c.w//SS; B=lambda a:a.reshape(h,SS,w,SS).swapaxes(1,2).reshape(h,w,SS*SS)
    lay,mat,lum=B(c.lay),B(c.mat),B(c.lum); on=(lay>0).sum(-1)>SS*SS/2
    weight=np.ones(len(NAMES)); weight[[ID[n] for n in ('black','white','gold','bill')]]=(1.25,1.15,1.35,1.2)
    votes=np.stack([((mat==i)&(lay>0)).sum(-1)*weight[i] for i in range(len(NAMES))],-1); M=votes.argmax(-1)
    same=(mat==M[...,None])&(lay>0); L=(lum*same).sum(-1)/np.maximum(same.sum(-1),1); Y=np.median(np.where(lay>0,lay,-1),-1)
    tone=np.zeros((h,w),int)
    for n,i in ID.items():
        q=M==i; tone[q]=np.searchsorted(STEPS[n],L[q])
    # a lone tone amid its own kind is noise
    for _ in range(2):
        t=tone.copy()
        for y,x in zip(*np.nonzero(on)):
            if not(0<y<h-1 and 0<x<w-1): continue
            v=[tone[b,a] for b,a in((y,x+1),(y,x-1),(y+1,x),(y-1,x)) if on[b,a] and M[b,a]==M[y,x]]
            if len(v)>=3 and tone[y,x] not in v: t[y,x]=sorted(v)[len(v)//2]
        tone=t
    # where one part passes before another the one behind falls into shadow
    for dy,dx in((0,1),(0,-1),(1,0),(-1,0)):
        n=np.roll(Y,(dy,dx),(0,1)); q=on&(n>Y)&(n>=5); tone[q]=0
    out=np.zeros((h,w,4),np.uint8)
    for n,i in ID.items():
        q=on&(M==i); out[q,:3]=np.array(RAMP[n])[np.minimum(tone[q],len(RAMP[n])-1)]
    out[on,3]=255; edge=ndi.binary_dilation(on)&~on; out[edge]=INK+(255,)
    return Image.fromarray(out)

def beat(u,lag,b=1.):
    """A wing at part `u` of the way down: reaching out on the way down, folded at the wrist on the way up."""
    f=math.sin(math.pi*u)**.8; arm=mix(76,-44,u); fore=mix(-22,40,u)
    if lag<0: return Wing(arm,fore,arm+22*f,fore-10*f,22,1,1)
    if lag>0: return Wing(arm+14*f,fore-8*f,arm-62*f,fore-52*f,10,1-.3*f,1-.14*f)
    return Wing(arm,fore,arm+4*f,fore-6*f,18,1,1)
REST=Wing(-16,-80,-14,-86,0,.8,.60,1,0)

def flying(lean,u,lag,**k):
    """In the air with the back at `lean`: the head stays level, the tail and the feet answer the wings."""
    up=smooth((lean-50)/28); w=replace(beat(u,lag),show=mix(.5,.72,up)); n=replace(w,show=mix(w.show,.95,smooth((u-.55)/.35))); swing=(u-.5)*2
    return Pose(**{**dict(lean=lean+2*swing,head=-(lean-34)*(.72 if lean>34 else .6)-3*swing,near=n,far=w,plane=mix(lean,16,up),yaw=mix(56,64,up),
        legs=.32*up,tail=-9*swing-8*up),**k})
def standing(**k):
    return Pose(**{**dict(lean=76,head=-30,legs=1,near=REST,far=replace(REST,long=.5),calm=True,yaw=42),**k})
def walking(a):
    return standing(lean=74+1.5*math.sin(2*a),head=-28+4*math.sin(2*a),step=(17*math.cos(a),max(0,11*math.sin(a)),-17*math.cos(a),max(0,-11*math.sin(a))),crouch=-3*abs(math.sin(a)))
def turning(y,u):
    """Coming about: he looks round first, and is narrowest when he faces us."""
    a=y*math.pi/2; w=beat(u,0)
    return flying(44,u,0,wide=mix(1,.62,math.sin(a)**1.5),facing=mix(1,1.12,math.sin(a)),yaw=mix(56,88,y),near=w,far=w)
