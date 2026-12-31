# kabart.py <pencere> : coğrafya tablosu -> yükselme alanı -> aşınma (asin) -> gölgeli kabartma. Çıktı: kopru/veri/kabartma_<ad>.png  (R gölge, G yükseklik 0-5 km, B göl)
import sys, os, json, subprocess, numpy as np; from PIL import Image, ImageDraw; from scipy.ndimage import gaussian_filter as G, zoom, distance_transform_edt as EDT
Image.MAX_IMAGE_PIXELS=None; sys.path.insert(0,os.path.dirname(os.path.abspath(__file__))); K=os.path.dirname(os.path.abspath(__file__)); W=os.path.expanduser('~/.cache/motor_onizleme/apo/arazi/')
PEN={'tr':((22.5,47.5,31.8,43.6),3600,'geo_tr.json','cografya'),'dogu':((36,48,34.6,41),3600,'geo_tr.json','cografya'),'hak':((41,47,34.6,38.6),3200,'geo_tr.json','cografya'),'kuzbati':((25.5,33.5,38.4,43),2800,'geo_tr.json','cografya'),'dunya':((-12,62,-10,62),3600,'geo_dunya.json','cografya_dunya')}
ad=sys.argv[1]; fs=.40 if ad=='dunya' else 1; (a,b,d,e),nx,gj,tablo=PEN[ad]; import importlib; C=importlib.import_module(tablo); kx=.777 if ad!='dunya' else .85
nx-=nx%8; ny=int(nx*(e-d)/((b-a)*kx)); ny-=ny%8; km=(e-d)*111/ny; rg=np.random.default_rng(3)
X=lambda lo:(lo-a)/(b-a)*nx; Y=lambda la:(e-la)/(e-d)*ny
geo=json.load(open(K+'/../kopru/veri/'+gj)); m=Image.new('L',(nx,ny)); g=ImageDraw.Draw(m)
for k in geo['kara']: p=k[1:]; g.polygon([(X(p[i]),Y(p[i+1])) for i in range(0,len(p)-1,2)],fill=255)
deniz=np.array(m)<128
q=6 if ad!='hak' else 8; sx,sy=nx//q,ny//q; lo=a+(np.arange(sx)+.5)/sx*(b-a); la=e-(np.arange(sy)+.5)/sy*(e-d); LO,LA=np.meshgrid(lo,la)
def gur(ol,oc,t):  # kesirli gürültü, enlem-boylama bağlı: bütün pencerelerde aynı yerde aynı kıvrım
    s=np.zeros_like(LO); w=1; T=0
    for o in range(oc):
        r=np.random.default_rng(100*t+o); f=ol*fs*2**o; u=(LO+20)*f*kx; v=(LA+20)*f; i=np.floor(u).astype(int); j=np.floor(v).astype(int); P=r.random((512,512)); fu=u-i; fv=v-j; fu=fu*fu*(3-2*fu); fv=fv*fv*(3-2*fv); h=lambda A,B:P[B%512,A%512]
        s+=w*((h(i,j)*(1-fu)+h(i+1,j)*fu)*(1-fv)+(h(i,j+1)*(1-fu)+h(i+1,j+1)*fu)*fv); T+=w; w*=.5
    return s/T
dx,dy=(gur(1.2,6,1)-.5)*.62/fs,(gur(1.2,6,2)-.5)*.62/fs; P,L=(LO+dx)*kx,LA+dy
# ovalar: yakınlık ağırlıklı ortalama
S=np.zeros_like(LO); Z=S.copy(); E0=S.copy(); us=3.2
for o in C.OVA: r=((P-o[0]*kx)**2+(L-o[1])**2+.01)**(-us/2); S+=r; Z+=r*o[2]; E0+=r*o[3]
Z/=S; E0/=S; kir=np.clip((gur(3.1,5,3)-.5)*3.4+.5,0,1); sirt=1-np.abs(gur(2.3,5,7)*2-1)*2.6; sirt=np.clip(sirt,0,1); R=E0*(.25+1.5*kir*.6+1.5*sirt); dag=np.zeros_like(LO); kiv=np.zeros_like(LO)
for tepe,gen,kv,N in C.SIRA:
    gen*=1.45; en=np.full_like(LO,9.); yan=np.zeros_like(LO)
    for (x0,y0),(x1,y1) in zip(N,N[1:]):
        x0,x1=x0*kx,x1*kx; vx,vy=x1-x0,y1-y0; l=vx*vx+vy*vy+1e-9; t=np.clip(((P-x0)*vx+(L-y0)*vy)/l,0,1); ux,uy=P-x0-t*vx,L-y0-t*vy; r=np.hypot(ux,uy); s=np.sign(ux*vy-uy*vx); k=r<en; yan=np.where(k,s*r,yan); en=np.minimum(en,r)
    f=np.exp(-(en/gen)**2*.9); h=max(0,tepe-.6)*f; w=1+kv*.8*np.sin(6.283*yan/(gen*.42)+14*gur(1.1,3,5)); dag=dag+(np.maximum(dag,h*w*(.22+.75*kir+.55*sirt))-dag)*.92
R=np.clip(R*.62+dag*.78,.004,3); E=np.maximum(Z,.0)+np.maximum(0,dag-Z*.55)
gol=Image.new('L',(nx,ny)); g=ImageDraw.Draw(gol)
for x,y,rx,ry,eg in C.GOL:
    if rx: g.polygon([(X(x+rx*np.cos(t)+eg*rx*np.sin(t)*(1 if eg>=0 else 1)*.8+.06*rx*np.sin(5*t+x)),Y(y+ry*np.sin(t)-eg*ry*np.cos(t)*.5+.10*ry*np.sin(3*t+y))) for t in np.linspace(0,6.283,60)],fill=255)
for p in C.GOLP: g.polygon([(X(x),Y(y)) for x,y in p],fill=255)
gol=np.array(gol)>127
buy=lambda A:np.array(Image.fromarray(A.astype('f4')).resize((nx,ny),Image.BICUBIC)); R=np.maximum(buy(R),.003).astype('f4'); E=buy(E); R[gol]=.002
su=(deniz|gol).astype('u1'); R.tofile(W+ad+'_R'); su.tofile(W+ad+'_D'); r=None if '--golge' in sys.argv else subprocess.run(['nice','-n','15',W+'asin',str(nx),str(ny),f'{km:.4f}',W+ad+'_R',W+ad+'_D',W+ad+'_z'],capture_output=True,text=True); r and print(r.stderr.strip().replace('\n',' | '))
z=np.fromfile(W+ad+'_z','f4').reshape(ny,nx); print('z',z.max(),np.percentile(z,[50,90,99]))
z=np.power(np.maximum(z,0)/np.percentile(z,99.7),.8)*(1.9 if ad=='kuzbati' else 3.2); zz=G(z,.8); ex={'tr':2.9,'dogu':3.4,'hak':3.3,'kuzbati':4.2,'dunya':4.2}[ad]; gy,gx=np.gradient(zz/km*ex*1.0*4)
def isik(az,el): az,el=np.radians(az),np.radians(el); n=1/np.sqrt(1+gx*gx+gy*gy); return np.clip((-gx*np.sin(az)*np.cos(el)+gy*np.cos(az)*np.cos(el)+np.sin(el))*n,0,None)
h=.62*isik(312,38)+.2*isik(262,45)+.18*isik(2,45); duz=.62*np.sin(np.radians(38))+.38*np.sin(np.radians(45)); ao=np.clip((zz-G(zz,7))/.35,-1,1)*.16+np.clip((zz-G(zz,30))/.7,-1,1)*.16
k=np.clip(1+(h/duz-1)*1.35+ao*1.2,.08,1.95)*(.86+.05*np.clip(E,0,4)); k[deniz]=1; k[gol]=1
O=np.stack([np.clip(k/2*255,0,255),np.clip(E/5*255,0,255),gol*255.],-1).astype('u1'); Image.fromarray(O).save(K+f'/../kopru/veri/kabartma_{ad}.png'); print(ad,nx,ny,'km/px',round(km,3))
v=np.where(deniz,.05,np.where(gol,.07,.36*k)); Image.fromarray((np.clip(v,0,1)**(1/1.6)*255).astype('u1')).resize((1400,int(1400*ny/nx)),Image.LANCZOS).save(W+ad+'.jpg',quality=88)
