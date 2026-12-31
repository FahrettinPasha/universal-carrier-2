// asin <nx> <ny> <hücre km> <R.f32> <deniz.u8> <çık.f32> : nehir aşınması (akarsu gücü, örtük çözüm) + yamaç yayılması. R = yükselme hızı 0..1
#include <stdio.h>
#include <stdlib.h>
#include <math.h>
#include <string.h>
typedef float f; static int NX,NY; static f DX;
typedef struct { f z; int i; } H; static H *hp; static int hn;
static inline void it(f z,int i){ int k=hn++; while(k){ int p=(k-1)>>2; if(hp[p].z<=z) break; hp[k]=hp[p]; k=p; } hp[k].z=z; hp[k].i=i; }
static inline H cek(void){ H r=hp[0], l=hp[--hn]; int k=0; for(;;){ int c=4*k+1; if(c>=hn) break; int e=c+4<hn?c+4:hn, m=c; for(int j=c+1;j<e;j++) if(hp[j].z<hp[m].z) m=j; if(hp[m].z>=l.z) break; hp[k]=hp[m]; k=m; } hp[k]=l; return r; }
static f *oku(const char*a,size_t n,size_t s){ void*p=malloc(n*s); FILE*g=fopen(a,"rb"); if(!g||fread(p,s,n,g)!=n){ fprintf(stderr,"oku %s\n",a); exit(1);} fclose(g); return p; }
static void adim(int nx,int ny,f dx,f*z,const f*U,const unsigned char*D,int say,f dt,f K,f m,f kd,int*sira,int*al,f*A,f*w,unsigned char*g){
  int n=nx*ny; const int ox[8]={1,1,0,-1,-1,-1,0,1}, oy[8]={0,1,1,1,0,-1,-1,-1};
  for(int s=0;s<say;s++){
    hn=0; memset(g,0,n); int c=0;
    for(int i=0;i<n;i++){ int x=i%nx,y=i/nx; if(D[i]||x==0||y==0||x==nx-1||y==ny-1){ if(D[i]) z[i]=0; int kiyi=!D[i]; if(D[i]) for(int k=0;k<8&&!kiyi;k++){ int a=x+ox[k],b=y+oy[k]; if(a>=0&&b>=0&&a<nx&&b<ny&&!D[b*nx+a]) kiyi=1; } g[i]=1; al[i]=i; if(kiyi) it(z[i],i); } }
    while(hn){ H h=cek(); int i=h.i,x=i%nx,y=i/nx; sira[c++]=i; f best=0; int r=al[i];
      if(!(D[i]||x==0||y==0||x==nx-1||y==ny-1)){ r=i; for(int k=0;k<8;k++){ int j=(y+oy[k])*nx+x+ox[k]; if(g[j]!=2) continue; f d=(h.z-w[j])/((k&1)?1.41421f:1.f); if(d>best){best=d;r=j;} } al[i]=r; }
      g[i]=2; w[i]=h.z;
      for(int k=0;k<8;k++){ int a=x+ox[k],b=y+oy[k]; if(a<0||b<0||a>=nx||b>=ny) continue; int j=b*nx+a; if(g[j]) continue; g[j]=1; f q=z[j]; if(q<=h.z) q=h.z+1e-5f+h.z*1e-6f; it(q,j); } }
    for(int i=0;i<n;i++) A[i]=dx*dx; for(int k=c-1;k>=0;k--){ int i=sira[k]; if(al[i]!=i) A[al[i]]+=A[i]; }
    for(int k=0;k<c;k++){ int i=sira[k],r=al[i]; if(r==i) { if(!D[i]) z[i]=z[i]*.98f; continue; } f q=w[i]*.85f+z[i]*.15f; int dg=(i%nx!=r%nx)&&(i/nx!=r/nx); f F=K*dt*powf(A[i],m)/(dx*(dg?1.41421f:1.f)); z[i]=(q+U[i]*dt+F*z[r])/(1+F); }
    f kk=kd*dt/(dx*dx); int alt=1+(int)(kk/.2f); kk/=alt; for(int a=0;a<alt;a++){ memcpy(w,z,n*sizeof(f)); for(int y=1;y<ny-1;y++) for(int x=1;x<nx-1;x++){ int i=y*nx+x; if(D[i]) continue; z[i]=w[i]+kk*(w[i-1]+w[i+1]+w[i-nx]+w[i+nx]-4*w[i]); } }
  } }
static void buyut(const f*a,int ax,int ay,f*b,int bx,int by){ for(int y=0;y<by;y++) for(int x=0;x<bx;x++){ f u=(x+.5f)*ax/bx-.5f,v=(y+.5f)*ay/by-.5f; if(u<0)u=0; if(v<0)v=0; int i=u,j=v; if(i>ax-2)i=ax-2; if(j>ay-2)j=ay-2; f p=u-i,q=v-j; b[y*bx+x]=(a[j*ax+i]*(1-p)+a[j*ax+i+1]*p)*(1-q)+(a[(j+1)*ax+i]*(1-p)+a[(j+1)*ax+i+1]*p)*q; } }
int main(int c,char**v){ NX=atoi(v[1]);NY=atoi(v[2]);DX=atof(v[3]); size_t n=(size_t)NX*NY; f*R=oku(v[4],n,4); unsigned char*D=(unsigned char*)oku(v[5],n,1);
  hp=malloc(n*sizeof(H)); int*sira=malloc(n*4),*al=malloc(n*4); f*A=malloc(n*4),*w=malloc(n*4),*z=NULL,*z2=malloc(n*4),*U=malloc(n*4); unsigned char*g=malloc(n),*d=malloc(n); int ox=0,oy=0; srand(7);
  const int bol[4]={8,4,2,1}, say[4]={140,50,20,8};
  for(int l=0;l<4;l++){ int q=bol[l],nx=NX/q,ny=NY/q; f dx=DX*q;
    for(int y=0;y<ny;y++) for(int x=0;x<nx;x++){ f s=0; int m=0; for(int b=0;b<q;b++) for(int a=0;a<q;a++){ s+=R[(y*q+b)*NX+x*q+a]; m+=D[(y*q+b)*NX+x*q+a]; } U[y*nx+x]=s/(q*q); d[y*nx+x]=m*2>q*q; }
    f*yeni=malloc((size_t)nx*ny*4); if(!z) for(int i=0;i<nx*ny;i++) yeni[i]=d[i]?0:.02f+.03f*(rand()/(f)RAND_MAX)+U[i]*.2f; else { buyut(z,ox,oy,yeni,nx,ny); for(int i=0;i<nx*ny;i++) yeni[i]=d[i]?0:yeni[i]*(1+.05f*(rand()/(f)RAND_MAX-.5f)); free(z); }
    z=yeni; adim(nx,ny,dx,z,U,d,say[l],.05f,.55f,.45f,l==3?.012f:.04f,sira,al,A,w,g); ox=nx;oy=ny; fprintf(stderr,"%d×%d tamam\n",nx,ny); }
  FILE*o=fopen(v[6],"wb"); fwrite(z,4,(size_t)ox*oy,o); fclose(o); printf("%d %d\n",ox,oy); }
