import numpy as np
from PIL import Image
A='/home/user/Struthio/.claude/worktrees/wf_0a97d10a-670-2/arcade/assets/art/'
near=np.array(Image.open(A+'background-near.webp').convert('RGBA'))
a=near[...,3]
H,W=a.shape
def runs(mask):
    # returns list of (start,end) for True runs
    d=np.diff(np.concatenate([[0],mask.astype(np.int8),[0]]))
    s=np.where(d==1)[0]; e=np.where(d==-1)[0]
    return list(zip(s,e))
for T in [1,4,8,16,32,64]:
    tot_blend=0; tot_spans=0; mx=0
    for y in range(H):
        clear=a[y]==0
        rs=[(s,e) for s,e in runs(clear) if e-s>=T]
        skip=sum(e-s for s,e in rs)
        tot_blend+=W-skip
        nspan=len(rs)+1
        tot_spans+=nspan; mx=max(mx,nspan)
    print('T=%d: blend px frac %.3f  spans/row %.1f max %d'%(T, tot_blend/(H*W), tot_spans/H, mx))
# corridor only
tot=0
widths=[]
for y in range(H):
    rs=runs(a[y]==0)
    best=max(rs,key=lambda r:r[1]-r[0]) if rs else (0,0)
    widths.append(best[1]-best[0])
    tot+=W-(best[1]-best[0])
print('corridor-only blend frac %.3f; corridor width min %d mean %.1f'%(tot/(H*W), min(widths), np.mean(widths)))
# where are solid pixels (>=240)?
print('alpha>=240 frac %.3f, 16..239 frac %.3f, 1..15 frac %.3f'%((a>=240).mean(), ((a>=16)&(a<240)).mean(), ((a>0)&(a<16)).mean()))
# extents of non-clear per row: leftmost/rightmost
nz=a>0
left_extent=[ (np.where(nz[y,:384])[0].max()+1 if nz[y,:384].any() else 0) for y in range(H)]
right_extent=[ (384+np.where(nz[y,384:])[0].min() if nz[y,384:].any() else 768) for y in range(H)]
print('left pillar reach max %d mean %.1f; right pillar start min %d mean %.1f'%(max(left_extent), np.mean(left_extent), min(right_extent), np.mean(right_extent)))
