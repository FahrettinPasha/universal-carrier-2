// Dağ oyucu: kabuk yükselir, akarsu yatağı oyar (stream power, Braun-Willett örtük çözüm), yamaç kayar. Çıktı: float32 yükseklik + akaçlama alanı
#include <stdio.h>
#include <stdlib.h>
#include <math.h>
#include <string.h>
static unsigned s = 77; static double R(void){ s ^= s<<13; s ^= s>>17; s ^= s<<5; return s/4294967296.0; }
static double hs(int x,int y){ unsigned h=x*374761393u+y*668265263u; h=(h^(h>>13))*1274126177u; return (h^(h>>16))/4294967296.0; }
static double nz(double x,double y){ int i=floor(x),j=floor(y); double a=x-i,b=y-j; a=a*a*(3-2*a); b=b*b*(3-2*b); return (hs(i,j)*(1-a)+hs(i+1,j)*a)*(1-b)+(hs(i,j+1)*(1-a)+hs(i+1,j+1)*a)*b; }
int main(int c,char**v){ int N=atoi(v[1]),ad=atoi(v[2]); double dx=atof(v[3]),SR=atof(v[5]),KK=atof(v[6]),EG=atof(v[7]); if(c>8) s=atoi(v[8]); double o1=R()*50,o2=R()*50; int n=N*N; float*Kx=malloc(n*4); float*h=calloc(n,4),*U=malloc(n*4),*A=malloc(n*4); int*r=malloc(n*4),*ord=malloc(n*4),*bas=malloc((n+1)*4),*don=malloc(n*4),*say=malloc((n+1)*4); float*L=malloc(n*4);
  for(int j=0;j<N;j++)for(int i=0;i<N;i++){ double x=(i-N/2.)/(N/2.),y=(j-N/2.)/(N/2.); double fb=0,am=.5,fr=1.7; for(int o=0;o<5;o++){ fb+=am*(1-fabs(2*nz(x*fr+o1+o*7,y*fr+o2+o*3)-1)); am*=.5; fr*=2.07; }
    double wx=x+.34*(nz(x*1.9+o1,y*1.9)-.5),wy=y+.34*(nz(x*1.9,y*1.9+o2)-.5),e=wx*.88+wy*.36,q=-wx*.30+wy*1.12,d=sqrt(e*e+q*q),kn=1-pow(fmax(fabs(x),fabs(y)),6); double u=d<.98?pow(1-d/.98,1.15):0; u*=(1-SR)+SR*1.55*fb; u+=.20*exp(-(pow(wx-.03,2)+pow(wy+.02,2))/.012)*(1-.3*SR); U[j*N+i]=u*fmax(kn,0); double kt=nz(x*7+o2,y*7+o1)*.6+nz(x*19,y*19+o2)*.4, bant=nz((x*.8+y*.6)*13+o1,(x*-.6+y*.8)*2.2); Kx[j*N+i]=pow(2.0,(kt-.5)*2.6+(bant-.5)*2.4); h[j*N+i]=R()*3+u*30+260*fb*(u>0); }
  double dt=1.0,K=2.2e-3*1.0,up=26; int DX[8]={1,1,0,-1,-1,-1,0,1},DY[8]={0,1,1,1,0,-1,-1,-1};
  for(int t=0;t<ad;t++){
    for(int k=0;k<n;k++){ int i=k%N,j=k/N; r[k]=k; L[k]=1; if(i==0||j==0||i==N-1||j==N-1) continue; double e=0; for(int q=0;q<8;q++){ int m=(j+DY[q])*N+i+DX[q]; double l=(q&1)?1.41421:1,g=(h[k]-h[m])/l; if(g>e){ e=g; r[k]=m; L[k]=l; } } }
    memset(bas,0,(n+1)*4); for(int k=0;k<n;k++) bas[r[k]+1]++; for(int k=0;k<n;k++) bas[k+1]+=bas[k]; memcpy(say,bas,(n+1)*4); for(int k=0;k<n;k++) don[say[r[k]]++]=k;
    int m=0; for(int k=0;k<n;k++) if(r[k]==k){ int b=m; ord[m++]=k; while(b<m){ int q=ord[b++]; for(int z=bas[q];z<bas[q+1];z++) if(don[z]!=q) ord[m++]=don[z]; } }
    for(int k=0;k<n;k++) A[k]=dx*dx; for(int z=m-1;z>=0;z--){ int k=ord[z]; if(r[k]!=k) A[r[k]]+=A[k]; }
    for(int z=0;z<m;z++){ int k=ord[z]; if(r[k]==k){ int i=k%N,j=k/N; if(!(i==0||j==0||i==N-1||j==N-1)) h[k]+=up*U[k]*dt; continue; } double f=KK*K*Kx[k]*pow(A[k],.46)*dt/(L[k]*dx)*22; h[k]=(h[k]+up*U[k]*dt+f*h[r[k]])/(1+f); }
    // yamaç: 41 dereceden dik olan kayar
    double tg=EG*dx; for(int g=0;g<2;g++) for(int j=1;j<N-1;j++)for(int i=1;i<N-1;i++){ int k=j*N+i; for(int q=0;q<8;q++){ int o=(j+DY[q])*N+i+DX[q]; double l=(q&1)?1.41421:1,f=h[k]-h[o]-tg*l*(.75+.5*hs(i>>2,j>>2)); if(f>0){ h[k]-=f*.22; h[o]+=f*.22; } } }
  }
  FILE*f=fopen(v[4],"wb"); fwrite(h,4,n,f); fwrite(A,4,n,f); fclose(f); double e=0; for(int k=0;k<n;k++) if(h[k]>e) e=h[k]; printf("en yüksek %.0f\n",e); return 0; }
