/* The Long Years. A borrowed moon through a drainage tunnel.
 * All marks on the window have permanent coordinates. The weather drifts
 * past them. Vines follow the same paths out of the water every season. */
#define YL(...) kas_line(fb,__VA_ARGS__)
#define YT(...) kas_line_taper(fb,__VA_ARGS__)
#define YB(...) kas_rect_fill(fb,__VA_ARGS__)
#define YR(...) kas_rect(fb,__VA_ARGS__)
#define YO(...) kas_disc(fb,__VA_ARGS__)
#define YC(...) kas_circle(fb,__VA_ARGS__)
#define YE(...) kas_ellipse_fill(fb,__VA_ARGS__)
#define YH(...) kas_ellipse(fb,__VA_ARGS__)
#define YA(...) kas_arc(fb,__VA_ARGS__)
#define YP(pat,...) do{const kas_pt yv_[]={__VA_ARGS__};kas_poly_fill(fb,yv_,(int)(sizeof(yv_)/sizeof(*yv_)),pat);}while(0)
enum {YS_STONE=KAS_PAT_CONCRETE,YS_INK=KAS_PAT(KAS_PAT_GREY,38),YS_TIN=KAS_PAT(KAS_PAT_GREY,15),YS_HATCH=KAS_PAT(KAS_PAT_SHADOW,1)};
static int ys_r(int a,int b,int n){return (int)(kas_hash2(a,b)%(unsigned)n);}
static void ys_nail(uint8_t *fb,int x,int y,int d){
    YO(x+2,y+2,d+3,1);YO(x,y,d+1,0);YO(x,y,d,1);
    YO(x,y,d-1,YS_HATCH);YA(x,y,d-1,34,131,2,0);
    YT(x-d/2,y+d/2,x+d/2,y-d/2,2,2,1);
}
static void ys_wood(uint8_t *fb,int y0,int seed){
    YB(0,y0,799,479,1);
    for(int j=0;j<30;j++){
        int y=y0+j*23,k=ys_r(j,seed,880)-40;
        if(y>=480)break;
        for(int i=0;i<80;i++){
            int a=j*331+i,x=ys_r(seed,a,950)-150,u=y+3+ys_r(a,seed,18),w=5+ys_r(a,24,111);
            int t=ys_r(a,2,3)-1;YL(x,u,x+w/2,u+t,0);YL(x+w/2,u+t,x+w,u,0);
        }
        YE(k,y+11,33,8,1);
        for(int l=1;l<=4;l++)YH(k,y+11,l*8,l*2,0);
        YL(0,y,800,y,0);
    }
}
static void ys_sky(uint8_t *fb,int seed,int season,int day){
    kas_clear(fb,1);
    for(int j=0;j<680;j++){
        int x=ys_r(seed,j,800),y=ys_r(j,seed,237);
        YL(x,y,x+(j%17?0:1),y,0);
        if(j%41==0){YL(x-3,y,x+3,y,0);YL(x,y-4,x,y+4,0);}
    }
    for(int i=0;i<260;i++){
        int x=ys_r(i,seed,900)-100,y=ys_r(i,146,120)+130;
        YL(x,y,x+ys_r(i,218,94),y,i%3==0);
    }
    /* Looming disk above the station. Alternating bright and dark shear
     * lines keep the layers of vapour distinct on the little display. */
    int a=297+seed%29,b=141-season*11,d=90;
    for(int j=0;j<5;j++)YC(a,b,d+j*j+(j!=0),0);
    YO(a,b,d-2,0);
    for(int i=0;i<77;i++){
        int x=a+ys_r(i,seed*2,180)-90,y=b+ys_r(i,84,180)-90;
        if((x-a)*(x-a)+(y-b)*(y-b)<6600){
            int h=ys_r(i,97,13)+3;
            YE(x,y,h,h*3/5,YS_STONE);
            if(i%4==0)YA(x,y,h,126,202,1,1);
        }
    }
    for(int j=0;j<7;j++){
        int x=ys_r(j,seed+day/8,660),y=73+ys_r(j,4,105);
        for(int i=0;i<13;i++){
            int l=ys_r(i,j,110);
            YT(x+i*2,y+i,x+i+l,y+i,1,1,(i<3||i>10)?0:1);
        }
    }
    /* Far smelters, iron ladders and chimneys. */
    for(int i=0;i<86;i++){
        int x=6+i*10,y=160+ys_r(i,seed*3,105),w=8+ys_r(i,seed+7,22);
        YB(x,y,x+w,339,YS_INK);YL(x,y,x+w,y,0);YL(x,y,x,y+88,0);
        for(int k=4;k<w-3;k+=6)for(int u=5;u<65;u+=11)YB(x+k,y+u,x+k+2,y+u+6,ys_r(i+u,k,2));
    }
    for(int j=0;j<4;j++){
        int x=75+j*46+(j>1?195:0),y=69+ys_r(j,seed,65),w=7+ys_r(j,seed+244,5);
        for(int l=0;l<21;l++){
            int k=3+ys_r(l,j,8);
            YE(x+3*l,y-2*l-5,k,k,YS_TIN);
        }
        YP(1,{x-w-3,269},{x-w,y},{x+w,y},{x+w+3,269});
        YL(x-w,y,x-w-3,269,0);
        for(int u=y;u<251;u+=21){
            YB(x-w-4,u,x+w+5,u+4,1);YL(x-w-4,u+1,x+w+3,u+1,0);
            for(int t=3;t<21;t+=3)YL(x-w+1,u+t,x-w+ys_r(t,u,6),u+t-1,0);
        }
        YL(x+w+6,y,x+w+6,267,0);YL(x+w+11,y,x+w+11,267,0);
        for(int u=y+3;u<266;u+=6)YL(x+w+6,u,x+w+11,u,0);
    }
    for(int j=0;j<22;j++){
        int x=j*39,y=195+ys_r(seed,j,56),w=45+ys_r(j,seed,38),r=w/2;
        YB(x,y,x+w,336,1);YL(x,y,x+w,y,0);YL(x,y,x,330,0);
        if(j%3==0){
            YP(1,{x-4,y},{x+r,y-r},{x+w+4,y});
            YL(x-4,y,x+r,y-r,0);YL(x+r,y-r,x+w+4,y,0);
            for(int i=3;i<r;i+=4)YL(x+r,y-r,x+i,y-3,0);
            YC(x+r,y-9,6,0);
        }else{
            YL(x+4,y-13,x+4,y,1);YL(x+w-6,y-13,x+w-6,y,1);YL(x+4,y-13,x+w-6,y-13,1);
        }
        for(int u=y+8;u<324;u+=20){
            for(int i=x+6;i<x+w-4;i+=8){
                int l=ys_r(i,u,6);
                YB(i,u,i+3,u+11,l>=2?l==4?YS_HATCH:0:1);
                YL(i,u+5,i+3,u+5,1);
            }
            YL(x+1,u-4,x+w-1,u-4,0);
        }
    }
    /* Raised train and rails. */
    for(int i=0;i<9;i++){
        int x=i*98;
        YB(x,291,x+11,365,1);YL(x+2,295,x+2,365,0);
        YT(x+6,296,x+74,367,6,6,1);YT(x+92,293,x+22,365,6,6,1);
        YL(x+6,294,x+80,367,0);
    }
    YB(0,270,799,305,1);YL(0,299,799,299,0);YL(0,269,799,269,0);
    int rail=ys_r(day,seed,515);
    for(int x=rail;x<rail+246;x+=82){
        YR(x,274,x+79,292,0);
        for(int h=4;h<72;h+=10)YB(x+h,278,x+h+6,287,h==44?YS_TIN:0);
    }
    for(int x=32;x<800;x+=147){
        YT(x,233,x,303,4,5,1);YL(x+1,233,x+1,297,0);
        for(int i=0;i<147;i++){
            int u=237+i*(147-i)/337;
            YL(x+i,u,x+i,u+2,1);kas_px(fb,x+i,u+2,0);
        }
    }
    YB(0,329,799,401,1);
    for(int i=0;i<540;i++){
        int x=ys_r(i,seed,800),y=ys_r(i,7,52)+329;
        YL(x,y,x+ys_r(i,270,33),y,0);
    }
    for(int i=0;i<450;i++){
        int x=ys_r(i+day,135,800),y=ys_r(i,2*day+1,329);
        if(season==0&&i<152){YL(x,y,x-2,y+10,0);YL(x+1,y,x-1,y+10,1);}
        if(season==3){YO(x,y,1+ys_r(i,408,2),0);}
    }
    for(int i=0;i<6;i++){
        int x=a-51+ys_r(i,seed+8,99),y=b+ys_r(i,seed+206,60)-35;
        YT(x-10,y-4,x,y,1,3,1);YT(x,y,x+9,y-7,3,1,1);
    }
}
static void ys_lintel(uint8_t *fb,int mask){
    /* Elliptical annulus. Restrict all details to the same overhead arc. */
    for(int x=0;x<800;x++){
        int u=x-400,h=148225-u*u;
        if(h<0)YB(x,0,x,393,1);
        else{
            int y=357-340*(int)kas_isqrt((unsigned)h)/385;
            YL(x,0,x,y,1);
        }
    }
    for(int j=0;j<14;j++){
        int r=385+j*(j>5?4:2);
        if(j!=4&&j!=9&&j!=11&&j!=12)YH(400,357,r,r-45,0);
    }
    for(int j=0;j<=20;j++){
        int t=128*j/20;
        ys_nail(fb,400+412*kas_icos(t)/1024,357-367*kas_isin(t)/1024,6);
    }
    for(int i=0;i<2;i++){
        int x=121+i*521;
        YB(x-14,112,x+14,386,1);
        YL(x-10,111,x-10,375,0);YL(x-7,111,x-7,375,0);YL(x+6,111,x+6,375,0);
        for(int y=142;y<380;y+=62)ys_nail(fb,x,y,5);
    }
    ys_wood(fb,367,2);
    YB(0,448,799,480,1);YL(0,451,799,451,0);YL(0,475,799,475,0);
    for(int i=0;i<16;i++){
        int x=42+31*i;
        YL(x,458,x-4,469,0);
        if(mask&(1<<i)){YT(x-7,458,x+3,469,2,2,0);YC(x-2,464,9,0);}
    }
}
static void ys_cat(uint8_t *fb){
    /* Back towards Kas with one ear turned. Tail on the near ledge. */
    YE(193,390,139,19,1);
    YT(218,394,288,407,22,15,1);YT(288,407,352,405,15,11,1);
    YT(352,405,382,416,11,8,1);YT(382,416,404,408,8,4,1);
    YL(289,399,353,400,0);YL(354,400,382,412,0);
    YP(1,{93,382},{98,349},{110,326},{137,295},{158,253},{148,232},{141,174},
       {167,195},{189,190},{213,194},{240,170},{232,218},{246,234},{237,249},
       {214,263},{217,292},{239,346},{245,376},{241,384},{260,390},{252,397},{122,397});
    YE(155,355,66,47,1);
    YE(197,369,52,36,1);
    YP(YS_INK,{213,194},{240,170},{227,206});
    YP(YS_INK,{146,183},{167,197},{149,211});
    const kas_pt p[]={{94,379},{91,361},{96,342},{112,321},{137,295},{158,253},{148,232},{141,174},
    {167,195},{189,190},{213,194},{240,170},{232,218},{246,234},{237,249},
    {214,263},{217,292},{239,346},{245,376},{241,384},{260,390}};
    for(int j=1;j<21;j++){
        kas_pt a=p[j-1],b=p[j];
        YL(a.x,a.y,b.x,b.y,0);
        if(j==7||j==11||j==14||j==15||j==12)YT(a.x,a.y,b.x,b.y,3,1,0);
        for(int k=0;k<14;k++){
            int x=a.x+(b.x-a.x)*k/14,y=a.y+(b.y-a.y)*k/14;
            int w=ys_r(k,j,12);
            if(j>8&&j<14)continue;
            if(w>3)YT(x,y,x+(j<8?1:-1)*w/3,y+w,1,1,0);
        }
    }
    for(int j=0;j<3;j++){
        YL(230,235+j*4,267,225+j*10,0);YL(230,236+j*4,267,226+j*10,1);
    }
    for(int t=0;t<9;t++)YA(147,361,46-t*2,60+t*4,139,1,0);
    for(int t=0;t<32;t++){
        int x=238+t*4,y=394+(t<12?t:12);
        YL(x,y-2,x+4,y-7+ys_r(t,3,5),0);
    }
    YL(250,405,288,414,0);YL(288,414,345,411,0);YL(347,411,382,419,0);
    YA(173,361,57,6,40,1,0);
    YT(154,268,215,278,5,4,YS_TIN);YO(213,285,6,0);YL(211,283,214,287,1);
}
/* Each serrated leaf is grown along the local midrib. */
static kas_pt ys_rot(int x,int y,int n,int d,int ang){
    return (kas_pt){x+(kas_icos(ang)*n+kas_isin(ang)*d)/1024,y+(kas_icos(ang)*d-kas_isin(ang)*n)/1024};
}
static void ys_leaf(uint8_t *fb,int x,int y,int angle,int span,int tint){
    kas_pt p[34];
    int w=span*3/10;
    for(int j=0;j<17;j++){
        int z=(kas_isin(8*j)*(w-(j&1?1:0)))/1024;
        int bend=(16-j)*j*span/720;
        p[j]=ys_rot(x,y,j*span/16,bend-z,angle);
        p[33-j]=ys_rot(x,y,j*span/16,bend+z,angle);
    }
    for(int i=1;i<=34;i++){
        kas_pt a=p[i-1],b=p[i%34];
        YT(a.x,a.y,b.x,b.y,4,4,1);
    }
    kas_poly_fill(fb,p,34,tint);kas_poly(fb,p,34,0);
    int ink=tint==0||tint==YS_HATCH;
    for(int j=0;j<16;j+=2){
        kas_pt k=ys_rot(x,y,j*span/16,(16-j)*j*span/720,angle);
        kas_pt l=ys_rot(x,y,(j+2)*span/16,(14-j)*(j+2)*span/720,angle);
        YT(k.x,k.y,l.x,l.y,span>50?2:1,1,ink);
        if(j<12){
            YL(k.x,k.y,p[j+4].x,p[j+4].y,ink);YL(k.x,k.y,p[29-j].x,p[29-j].y,ink);
        }
    }
}
static void ys_bloom(uint8_t *fb,int x,int y,int span,int seed){
    for(int j=0;j<13;j++){
        int t=j*256/13+seed%7;
        kas_pt a=ys_rot(x,y,span/2,-span/5,t),b=ys_rot(x,y,span/2,span/5,t);
        kas_pt c=ys_rot(x,y,span,0,t);
        YO(c.x,c.y,span/4+2,1);
        YP(1,{x,y},{a.x,a.y},{c.x,c.y},{b.x,b.y});
        YO(c.x,c.y,span/4,0);
        YT(x,y,c.x,c.y,1,span/2,0);
        YT(x,y,c.x,c.y,3,1,1);
    }
    YO(x,y,span/2+3,1);YO(x,y,span/2,YS_TIN);
    for(int j=0;j<span*2;j++){
        kas_pt a=ys_rot(x,y,(int)kas_isqrt((unsigned)j*span)/3,0,j*98);
        YO(a.x,a.y,1,1);
    }
}
static void ys_vine(uint8_t *fb,const kas_pt *p,int n,int age,int season,int seed,int thin){
    if(age<0)return;
    int m=age/18;
    for(int j=0;j<n-1&&j<=m;j++){
        kas_pt a=p[j],b=p[j+1];int f=j<m?18:age%18;
        b.x=a.x+(b.x-a.x)*f/18;b.y=a.y+(b.y-a.y)*f/18;
        int w=thin?8:13-j/5;
        YT(a.x,a.y,b.x,b.y,w+3,w+2,1);
        YT(a.x-1,a.y,b.x-1,b.y,w-1,w-2,0);
        YT(a.x+1,a.y,b.x+1,b.y,w/2,w/2,1);
        YL(a.x,a.y,b.x,b.y,0);
    }
    for(int j=1;j<n&&j<=m;j++){
        if(season==3&&j%3==1)continue;
        int x=p[j].x,y=p[j].y,tilt=ys_r(seed,j,25)-12;
        int dir=j&1?13:117;
        int shade=season==3?YS_HATCH:season==2?YS_INK:ys_r(seed,j,4)==0?1:0;
        int size=19+ys_r(j,seed,thin?13:32);
        if(j==m&&j<n-1)size=size*(age%18+2)/20;
        if(size>7)ys_leaf(fb,x,y,(y<50?-dir:dir)+tilt,size,shade);
        if((j+seed)%4==0&&age>=j*18+14&&season<3){
            int a=y<52?(dir==13?157:228):(dir==13?98:30);
            kas_pt k=ys_rot(x,y,size,0,a);
            YT(x,y,k.x,k.y,4,2,1);YL(x,y,k.x,k.y,0);
            if(season==2){
                for(int t=0;t<3;t++){
                    int u=k.x+(t-1)*8,v=k.y+(t%2)*10;
                    YO(u,v,7,1);YC(u,v,5,0);YO(u-2,v-2,1,0);
                }
            }else ys_bloom(fb,k.x,k.y,thin?9:12+ys_r(seed,j,9),seed);
        }
    }
}
static void ys_jar(uint8_t *fb,int seed,int day,int season){
    YE(560,428,187,18,1);YE(526,420,120,15,YS_HATCH);YE(526,417,120,14,1);YH(526,416,117,13,0);
    for(int j=0;j<4;j++)YH(526,413-j*2,106,11,0);
    YO(526,322,101,1);YO(526,322,97,0);YO(526,322,94,1);
    YA(526,322,89,161,245,2,0);YA(526,322,93,-47,59,3,0);
    YA(526,322,85,100,158,5,0);YA(526,322,79,113,156,2,0);
    YA(526,322,84,1,36,3,0);
    for(int j=0;j<78;j++){
        int t=ys_r(seed+j,97,238)-59,d=ys_r(j,2,14)+74;
        kas_pt a=ys_rot(526,322,d,0,t);
        YL(a.x,a.y,a.x+2,a.y+2,0);
    }
    /* Roots and their reflections. */
    for(int j=0;j<26;j++){
        int x=506+ys_r(seed,j,39),y=326;
        for(int i=0;i<13&&day>i*4;i++){
            int u=x+ys_r(j+i*5,seed,17)-8,v=y+4+ys_r(seed+i,j,4);
            if((u-526)*(u-526)+(v-322)*(v-322)>6600)break;
            YT(x,y,u,v,i<3?3:1,1,0);x=u;y=v;
        }
    }
    for(int i=0;i<96;i++){
        int x=452+ys_r(i,seed,148),y=345+ys_r(i,88,51);
        if((x-526)*(x-526)+(y-322)*(y-322)<6700)YL(x,y,x+1,y,0);
    }
    YE(526,330,82,13,YS_INK);YH(526,330,82,13,0);
    for(int s=0;s<7;s++){
        int x=496+ys_r(seed,s,61),y=319+ys_r(s,seed,13);
        YE(x,y,6,3,1);YH(x,y,6,3,0);
    }
    if(day>0){
        int h=day>45?95:10+day*85/45;
        YT(526,326,514,326-h/2,10,8,0);YT(514,326-h/2,529,326-h,8,6,0);
        YT(528,326,516,326-h/2,5,3,1);
        if(day>9)ys_leaf(fb,521,302,112,25,1);
        if(day>15)ys_leaf(fb,519,302,17,39,YS_INK);
        if(day>24)ys_leaf(fb,517,285,135,40,1);
        if(day>33)ys_leaf(fb,522,264,0,47,1);
    }
    YA(526,322,86,89,129,1,0);
    YP(1,{481,237},{481,219},{566,219},{566,242},{545,239},{521,238});
    YE(524,237,44,8,1);
    for(int y=239;y>=218;y-=5){YE(524,y,46,7,1);YH(524,y,46,7,0);}
    YE(524,216,46,7,0);YE(524,216,43,5,1);
    const kas_pt v[]={{526,218},{537,199},{553,178},{548,151},{538,134},{538,115},{559,100},{586,99},{613,111},{633,128},{648,156},{645,182},{648,203},{670,220},{694,220},{712,205},{716,185},{704,170},{688,170},{684,181},{694,188}};
    const kas_pt u[]={{550,160},{528,147},{510,129},{502,110},{505,87},{494,68},{467,56},{443,45},{417,40},{389,32},{363,32},{334,36},{306,42},{276,44},{245,52},{223,62},{205,77},{193,99},{197,113},{214,123},{230,114},{232,98},{221,90},{209,97}};
    const kas_pt t[]={{525,218},{507,194},{482,184},{462,189},{448,206},{433,218},{412,221},{394,209},{390,190},{402,177},{413,180},{416,191}};
    ys_vine(fb,u,24,(day-377)*414/1080,season,seed+7,0);
    ys_vine(fb,v,21,(day-45)*360/980,season,seed,0);
    ys_vine(fb,t,12,(day-110)*198/499,season,seed+11,1);
}
static void ys_plate(uint8_t *fb,int seed,int season){
    /* A glass negative. The smelter and the gap in the bridge are reversed. */
    YB(68,66,361,278,1);YR(70,68,359,275,0);YR(74,72,355,276,0);
    YB(83,82,346,256,0);
    for(int i=0;i<173;i++){
        int x=86+ys_r(seed,i,230),y=84+ys_r(i,42,107);
        YL(x,y,x+ys_r(i,701,21),y,1);
    }
    int mx=257-seed%37,my=135-3*season;
    YO(mx,my,42,1);YC(mx,my,45,1);YC(mx,my,47,1);
    for(int i=0;i<33;i++){
        int x=84+i*8,y=150+ys_r(i,seed,61);
        YB(x,y,x+6,238,YS_STONE);YL(x,y,x,213,1);
    }
    for(int i=0;i<3;i++){
        int x=120+23*i,y=117+ys_r(seed,i,35);
        for(int k=0;k<9;k++)YO(x-3*k,y-2*k-5,6+k/3,YS_HATCH);
        YB(x-5,y,x+5,206,0);YR(x-5,y,x+5,206,1);
        for(int k=y;k<195;k+=12)YB(x-6,k,x+6,k+2,1);
    }
    for(int i=0;i<10;i++){
        int x=84+i*26,y=174+ys_r(i+3,seed,25);
        YB(x,y,x+25,226,0);YR(x,y,x+25,226,1);
        for(int a=0;a<3;a++)for(int b=0;b<3;b++)
            YB(x+4+7*a,y+4+9*b,x+7+7*a,y+8+9*b,1);
    }
    YB(83,219,346,235,0);YR(83,219,346,235,1);
    for(int i=0;i<4;i++){
        int x=115+i*66;
        YR(x,221,x+59,232,1);
        for(int j=0;j<7;j++)YB(x+3+8*j,223,x+7+8*j,230,1);
    }
    for(int i=0;i<19;i++){
        int x=85+i*14;
        YB(x,236,x+3,255,1);YL(x+3,236,x+13,255,1);
    }
    for(int x=78;x<360;x+=17)YB(x,75,x+7,78,0);
    YT(98,77,167,171,3,1,0);YL(101,77,170,171,0);
    YT(265,164,346,251,1,9,0);YL(259,164,333,248,0);
}
static void ys_case(uint8_t *fb,int seed,int season,int mask){
    /* Pinned lid, bevelled lip, brass clasp and quarter index. */
    YP(1,{15,31},{381,31},{429,243},{461,426},{413,463},{12,454});
    YP(YS_HATCH,{31,40},{362,40},{396,257},{46,257});
    for(int i=0;i<5;i++){
        int p=i*4;
        YL(18+p,25+p,380-p,25+p,0);YL(18+p,25+p,42+p,260,0);
        YL(380-p,25+p,402-p,260,0);
    }
    for(int j=0;j<3;j++){
        int x=44+153*j;
        ys_nail(fb,x,47,6);
    }
    YP(1,{38,167},{414,167},{442,298},{396,438},{12,438},{12,297});
    for(int i=0;i<7;i++){
        int x=22+i*3;
        YL(x,293,x+26,171,0);YL(384+i*4,171,396+i*6,292,0);
    }
    for(int j=0;j<2;j++){
        int x=48+j*283;
        YB(x,132,x+50,215,1);YR(x,132,x+50,215,0);
        for(int i=0;i<5;i++)YL(x,160+i*2,x+50,160+i*2,0);
        ys_nail(fb,x+13,146,5);
    }
    ys_plate(fb,seed,season);
    for(int j=0;j<8;j++){
        int x=65-3*j,y=253+6*j;
        YB(x,y,x+295,304,1);YR(x,y,x+295,304,0);YL(x+6,y+2,x+289,y+2,0);
        YT(x+8+j*11,y,x+25+j*11,y+3,1,2,0);
    }
    YB(15,299,399,442,1);YR(15,299,399,442,0);
    for(int i=0;i<162;i++){
        int x=22+ys_r(i,4,319),y=308+ys_r(i,19,129);
        YL(x,y,x+ys_r(i,62,42),y-ys_r(i,21,2),0);
    }
    for(int i=0;i<5;i++){
        int j=2*i+i*i/3;
        YL(14,300+j,399,300+j,0);
        YL(14,442-j,399,442-j,0);
        YL(399,300+j,425,205+j,0);
        YL(399,442-j,425,340-j,0);
        YL(425,205+j,425,340,0);
    }
    for(int j=0;j<2;j++){
        int x=16+j*351;
        YB(x,301,x+29,441,1);YR(x,301,x+29,441,0);YR(x+4,304,x+25,439,0);
        for(int l=0;l<4;l++)ys_nail(fb,x+14,317+l*36,6);
    }
    YB(55,337,356,404,1);YR(55,337,356,404,0);YR(59,341,352,400,0);
    for(int j=0;j<16;j++){
        int x=76+(j%8)*35,y=359+(j/8)*24;
        if(mask&(1<<j)){YO(x,y,10,0);YO(x,y,8,1);YO(x-2,y-2,4,0);}
        else{YC(x,y,8,0);YL(x-3,y+3,x+3,y-3,0);}
    }
    YB(177,292,238,347,1);YR(177,292,238,347,0);
    for(int k=0;k<4;k++)YL(177,296+3*k,238,296+3*k,0);
    YO(208,329,20,1);YC(208,329,20,0);YO(208,329,16,0);
    YO(208,324,6,1);YT(208,323,208,339,4,10,1);
    ys_nail(fb,186,320,5);ys_nail(fb,230,320,5);
}
static void ys_album(uint8_t *fb,int seed,int day,int season,int mask){
    ys_wood(fb,0,882);
    YP(1,{340,50},{736,75},{790,467},{331,462});
    YP(0,{378,50},{758,83},{707,457},{337,412});
    for(int i=0;i<4;i++){
        YL(342+i,410,588+i,222,1);YL(588+i,222,704+i,452,1);
        YL(380+i,56,568+i,284,1);YL(568+i,284,752+i,89,1);
    }
    ys_case(fb,seed,season,mask);
    YP(1,{422,34},{711,17},{752,392},{469,431});
    YP(0,{426,38},{704,12},{741,390},{461,418});
    YL(435,47,697,23,1);YL(435,47,469,409,1);
    YL(469,409,732,382,1);YL(732,382,697,23,1);
    YP(YS_TIN,{426,38},{478,34},{431,92});YL(478,34,431,92,1);
    for(int i=0;i<190;i++){
        int x=475+ys_r(seed,i,221),y=46+ys_r(i,770,327);
        YL(x,y,x+ys_r(i,99,3),y,1);
    }
    /* A twig taped to the page. Stems are numbered on the reverse. */
    const kas_pt p[]={{544,360},{552,316},{563,298},{568,271},{580,243},{584,206},{607,182},{613,153},{639,121},{643,100}};
    for(int j=0;j<9;j++){
        kas_pt a=p[j],b=p[j+1];
        YT(a.x,a.y,b.x,b.y,10-j,9-j,1);YL(a.x,a.y,b.x,b.y,0);
        if(j>0){
            int angle=(j%2?8:116)+ys_r(seed,j,16)-6;
            int span=(j<5?93:54)+ys_r(seed+3,j,18);
            if(j==2)span-=22;
            if(j==8)span-=23;
            ys_leaf(fb,a.x,a.y,angle,span,(j+season)%3?1:YS_INK);
        }
    }
    YT(583,205,541,112,4,2,1);YT(557,150,503,133,3,2,1);
    if(season<2){
        ys_bloom(fb,541,110,season?46:34,seed);ys_bloom(fb,503,133,16,seed);
        ys_bloom(fb,643,100,27,seed+5);
    }else{
        ys_leaf(fb,541,112,71,49,1);ys_leaf(fb,643,100,43,53,YS_INK);
        for(int j=0;j<7;j++){
            int x=492+ys_r(j,seed,32),y=114+ys_r(seed,j,41);
            YO(x,y,9,1);YC(x,y,6,0);YO(x-2,y-1,2,0);
        }
    }
    YP(YS_TIN,{516,320},{577,329},{574,346},{513,337});
    YL(516,320,577,329,1);YL(513,337,574,346,1);
    YL(490,378,688,359,1);
    char s[]="DAY 0000";
    for(int i=0;i<4;i++){s[7-i]=(char)('0'+day%10);day/=10;}
    kas_text(fb,594,336,s,-1,2,1,KAS_TEXT_HAND,seed);
    /* Mechanical pencil. */
    YT(749,66,776,345,25,23,1);YT(748,63,775,342,19,18,0);
    YT(748,62,775,342,14,15,1);YT(744,61,771,342,3,2,0);
    YP(1,{764,337},{787,336},{778,389});YP(0,{765,342},{785,340},{778,377});
    for(int i=0;i<10;i++)YL(761,311+i*3,784,309+i*3,0);
    YT(732,68,739,145,6,5,1);YL(732,68,739,145,0);YL(731,68,750,66,0);
}
static void yr_sill(uint8_t *fb,int view,int day,int season,int seed,int mask){
    if(view){ys_album(fb,seed,day,season,mask);return;}
    ys_sky(fb,seed,season,day);
    ys_lintel(fb,mask);
    ys_cat(fb);
    ys_jar(fb,seed,day,season);
}
#undef YL
#undef YT
#undef YB
#undef YR
#undef YO
#undef YC
#undef YE
#undef YH
#undef YA
#undef YP
