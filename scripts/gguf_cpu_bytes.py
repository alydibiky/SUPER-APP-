# Measures a tensor's exact bytes from a GGUF header (for catalog cpu_bytes). Usage: python3 -I scripts/gguf_cpu_bytes.py <first 4 MB of the part> <full file size>
import struct,sys
d=open(sys.argv[1],'rb').read(); fsize=int(sys.argv[2]); o=0
def r(f):
    global o; v=struct.unpack_from(f,d,o); o+=struct.calcsize(f); return v[0]
def s():
    global o; n=r('<Q'); v=d[o:o+n]; o+=n; return v.decode('utf8','replace')
def skip(t):
    global o
    if t==8: s(); return
    if t==9:
        et=r('<I'); n=r('<Q'); [skip(et) for _ in range(n)]; return
    o+= {0:1,1:1,2:2,3:2,4:4,5:4,6:4,7:1,10:8,11:8,12:8}[t]
align=32
r('<I'); r('<I'); nt=r('<Q'); nk=r('<Q')
for _ in range(nk):
    k=s(); t=r('<I')
    if k=='general.alignment': align=r('<I')
    else: skip(t)
ts=[]
for _ in range(nt):
    n=s(); nd=r('<I'); [r('<Q') for _ in range(nd)]; r('<I'); ts.append((r('<Q'),n))
start=(o+align-1)//align*align
ts.sort(); data=fsize-start
for i,(off,n) in enumerate(ts):
    end=ts[i+1][0] if i+1<len(ts) else data
    if n.startswith('per_layer_token_embd'): print(n, end-off, round((end-off)/2**30,2),'GiB')
