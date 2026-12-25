import numpy as np
from PIL import Image
A='/home/user/Struthio/.claude/worktrees/wf_0a97d10a-670-2/arcade/assets/art/'
near=np.array(Image.open(A+'background-near.webp').convert('RGBA'))
a=near[...,3]
H,W=a.shape
def runs_of(cls_row):
    # list of (cls,start,end)
    out=[]; s=0
    for x in range(1,W+1):
        if x==W or cls_row[x]!=cls_row[s]:
            out.append((cls_row[s],s,x)); s=x
    return out
for solid_at in [255,240]:
    cls=np.where(a==0,0,np.where(a>=solid_at,2,1)).astype(np.int8)
    for T in [4,8,16,32]:
        blend=0; copy=0; nspans=0
        for y in range(0,H):
            rs=runs_of(cls[y])
            # merge: runs of clear/solid shorter than T become mixed
            kinds=[(c if (c!=1 and e-s>=T) else 1, s, e) for c,s,e in rs]
            # merge adjacent same kinds
            merged=[]
            for k,s,e in kinds:
                if merged and merged[-1][0]==k: merged[-1]=(k,merged[-1][1],e)
                else: merged.append((k,s,e))
            for k,s,e in merged:
                if k==1: blend+=e-s
                elif k==2: copy+=e-s
            nspans+=sum(1 for k,_,_ in merged if k!=0)
        print('solid>=%d T=%d: blend %.3f copy %.3f  drawn spans/row %.1f'%(solid_at,T,blend/(H*W),copy/(H*W),nspans/H))
