import numpy as np
from PIL import Image
A='/home/user/Struthio/.claude/worktrees/wf_0a97d10a-670-2/arcade/assets/art/'
rear=np.array(Image.open(A+'background-rear.webp').convert('RGBA')).astype(np.float64)
near=np.array(Image.open(A+'background-near.webp').convert('RGBA')).astype(np.float64)
LR,LG,LB=0.2126,0.7152,0.0722
def to_linear(v):
    s=v/255.0
    return np.where(s<=0.04045, s/12.92, ((s+0.055)/1.055)**2.4)
def to_srgb(v):
    c=np.where(v<=0.0031308, v*12.92, 1.055*np.maximum(v,1e-12)**(1/2.4)-0.055)
    return np.clip(np.round(c*255),0,255)
def depth(p, gain, desat, haze, hazeK):
    rgb=to_linear(p[...,:3])*gain
    L=(LR*rgb[...,0]+LG*rgb[...,1]+LB*rgb[...,2])[...,None]
    rgb=rgb+(L-rgb)*desat
    rgb=rgb+(np.array(haze)-rgb)*hazeK*0.2
    out=p.copy(); out[...,:3]=to_srgb(rgb)
    return out
R=depth(rear,0.52,0.36,[0.010,0.016,0.034],0.50)
N=depth(near,0.80,0.18,[0.006,0.010,0.022],0.25)
np.save('rear_graded.npy',R.astype(np.uint8)); np.save('near_graded.npy',N.astype(np.uint8))
Image.fromarray(R.astype(np.uint8)).save('rear_graded.png')
Image.fromarray(N.astype(np.uint8)).save('near_graded.png')
print('rear alpha min', rear[...,3].min())
# near alpha classes
a=near[...,3]
print('near alpha: clear %.3f solid %.3f mixed %.3f'%((a==0).mean(), (a==255).mean(), ((a>0)&(a<255)).mean()))
# histogram of alpha
h=np.bincount(a.astype(int).ravel(), minlength=256)
print('alpha hist head', h[:20], 'tail', h[236:])
# spans per row
def spans(row):
    cls=np.where(row==0,0,np.where(row==255,2,1))
    return 1+np.count_nonzero(np.diff(cls))
sp=[spans(a[y]) for y in range(a.shape[0])]
print('spans per row: mean %.1f max %d'%(np.mean(sp), np.max(sp)))
# rear stats
hi=R[...,:3].max(axis=2)/255.0
H=1682
ys=np.arange(2304)[:,None]; xs=np.arange(768)[None,:]
g2=(xs+0.5-608)**2+(ys+0.5-254)**2
sky=(ys<=H-330)
starpix=sky&(hi>=0.42)&(g2>=20000)
print('bright sky pixels (pre-hash):', starpix.sum(), 'rows', np.unique(np.where(starpix)[0]).size)
lit=np.clip((hi-0.16)*3,0,1)
city=(ys>=H-540)&(ys<=H+6)
print('city rows', H-540, H+6, 'lit>0 pixels:', (city&(lit>0)).sum(), 'of', city.sum()*768)
floor=(ys>=H+2)
print('floor rows from', H+2, 'lit>0 pixels:', (floor&(lit>0)).sum(), 'of', (2304-H-2)*768)
# deltas significance
base=R[...,:3]
mx=base.max(axis=2)
print('floor: pixels with 0.10*max>=0.5:', (floor&(mx*0.10>=0.5)).sum())
print('floor: pixels with max==0:', (floor&(mx==0)).sum())
print('city: pixels with 0.1*lit*max>=0.5:', (city&(0.1*lit*mx>=0.5)).sum())
# near gold / cyan
nb=N[...,:3]/255.0
r,g,b=nb[...,0],nb[...,1],nb[...,2]
nhi=nb.max(axis=2)
gold=np.clip((r-b-0.20)*3,0,1)*(g>=b)*(nhi>=0.35)*(a>0)
cyan=np.clip((np.minimum(g,b)-r-0.12)*3.333,0,1)*(a>0)
print('near gold pixels:', (gold>0).sum(), 'cyan pixels:', (cyan>0).sum(), 'of opaque-ish', (a>0).sum())
print('near gold significant (0.9*gold*max*255>=0.5):', ((0.9*gold*nhi*255)>=0.5).sum())
print('near cyan significant (0.22*cyan*max*255>=0.5):', ((0.22*cyan*nhi*255)>=0.5).sum())
# rear cyan? (cyan term applies to near only: near*0.22*...)
# per-row counts
gr=(gold>0).sum(axis=1); cr=(cyan>0).sum(axis=1)
print('gold per row mean %.1f max %d; cyan per row mean %.1f max %d'%(gr.mean(), gr.max(), cr.mean(), cr.max()))
