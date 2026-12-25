import sys, collections
G = '/home/user/Struthio/.claude/worktrees/wf_f380b2f0-f8c-4/arcade/tests/golden/'
def canon(b):
    flap = (b>>2)&1
    out = b & 3
    if flap: out |= b & 0b11100
    out |= b & 0b100000
    if b & 0b1000000: out |= b & 0b11000000
    return out
def runs(seq):
    out=[]; i=0; n=len(seq)
    while i<n:
        j=i
        while j<n and seq[j]==seq[i]: j+=1
        out.append((seq[i], j-i)); i=j
    return out
def digits(n, base):
    d=0
    while True:
        d+=1; n//=base
        if n==0: return d
def simple(seq, base, value_cost=lambda v:1):
    # value + count(omitted when 1)
    total=0
    for v,l in runs(seq):
        total += value_cost(v) + (0 if l==1 else digits(l, base))
    return total
def is_hold(v): return v & ~3 == 0
def vcost(v):
    return 1 + (1 if v & 0b1000000 else 0)
def blip(seq, base, value_cost=vcost, minus=0):
    # holds: [H][n] n>=1 default 1 ; beats: [F][m] m>=0 default 0, m = ticks of current hold after
    total=0; i=0; n=len(seq); hold=None
    while i<n:
        v=seq[i]
        if is_hold(v):
            j=i
            while j<n and seq[j]==v: j+=1
            l=j-i
            total += value_cost(v) + (0 if l==1 else digits(l-minus, base))
            hold=v; i=j
        else:
            j=i+1
            while hold is not None and j<n and seq[j]==hold: j+=1
            m=j-i-1
            total += value_cost(v) + (0 if m==0 else digits(m-minus, base))
            i=j
    return total
for name in ['climb','mortal','wild','wild_mortal']:
    raw=open(G+name+'.frames','rb').read()
    seq=[canon(b) for b in raw]
    print(name, len(seq), 'ticks; distinct canonical', len(set(seq)), 'runs', len(runs(seq)))
    for base in (10, 12, 16, 22, 24, 32):
        print(f'   base {base:2}: simple {simple(seq, base, vcost):6}  blip {blip(seq, base):6}')
    if name=='wild':
        s36=seq[:36000]
        print('   first 36000 (10 min): simple22', simple(s36,22,vcost), 'blip22', blip(s36,22))
