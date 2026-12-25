import sys, numpy as np
from PIL import Image
for f in sys.argv[1:]:
    b=np.fromfile(f,dtype=np.uint8)
    if b.size==768*1152*4: a=b.reshape(1152,768,4)
    else: print('skip',f,b.size); continue
    Image.fromarray(a[...,:3]).save(f.replace('.rgba','.png'))
    print(f, a[...,3].min(), a[...,3].max())
