import cv2,numpy as np,sys,glob,os
from concurrent.futures import ProcessPoolExecutor as X
def is_(p):
    cv2.setNumThreads(1); c=cv2.VideoCapture(p); L=[];O=[]
    while True:
        ok,f=c.read()
        if not ok: break
        g=cv2.resize(cv2.cvtColor(f,cv2.COLOR_BGR2GRAY),(960,540),interpolation=cv2.INTER_AREA); h=g.astype(np.float32); O.append(float(np.abs(h-cv2.blur(h,(3,3))).mean())); L.append(cv2.resize(g,(480,270),interpolation=cv2.INTER_AREA).astype(np.float32))
    d=np.array([0,0]+[float(np.abs(a-2*b+c).mean()) for a,b,c in zip(L,L[1:],L[2:])]); m=np.array([np.median(d[max(0,i-6):i+7]) for i in range(len(d))]); z=[(i-1,round(float(d[i]/max(m[i],.05)),1)) for i in range(2,len(d)) if d[i]>1.7*m[i] and d[i]>.35]
    O=np.array(O); mo=np.array([np.median(O[max(0,i-6):i+7]) for i in range(len(O))]); return os.path.basename(p)[:-4],round(100*float(np.std(O/mo)),1),z
if __name__=='__main__':
    with X(4) as x: R=list(x.map(is_,sorted(glob.glob(sys.argv[1]+'/*.mp4'))))
    print('nabız % ortanca',np.median([r[1] for r in R]),'en kötü',sorted([(r[1],r[0]) for r in R])[-3:])
    for r in R:
        if r[2]: print(r[0],'sıçrama',r[2][:8])
