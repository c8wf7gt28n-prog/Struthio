/* Inner Life. Three reverse shots, composed from Kas's portrait negatives
 * and etched props. Model and skyline use the same family of silhouettes.
 * All shadows, filament routes and marks are regenerated from the turn. */
#define KP_P(...) do{const kas_pt a_[]={__VA_ARGS__};kas_poly_fill(fb,a_,(int)(sizeof a_/sizeof *a_),shade);}while(0)
#define KP(c,...) do{const int shade=(c);KP_P(__VA_ARGS__);}while(0)
#define KL(...) kas_line(fb,__VA_ARGS__)
#define KT(...) kas_line_thick(fb,__VA_ARGS__)
#define KR(...) kas_rect_fill(fb,__VA_ARGS__)
#define KD(...) kas_disc(fb,__VA_ARGS__)
#define KC(...) kas_circle(fb,__VA_ARGS__)
#define KE(...) kas_ellipse_fill(fb,__VA_ARGS__)
#define KA(...) kas_arc(fb,__VA_ARGS__)
enum { KP_S=KAS_PAT(KAS_PAT_SHADOW,1),KP_A=KAS_PAT(KAS_PAT_GREY,17),
       KP_B=KAS_PAT(KAS_PAT_GREY,43),KP_C=KAS_PAT(KAS_PAT_CONCRETE,0),KP_D=KAS_PAT_DARK };
static int kp_rand(int i,int j,int count){return (int)(kas_hash2(i,j)%(unsigned)count);}
static void kp_rivet(uint8_t *fb,int x,int y,int r){
    KD(x+2,y+2,r+3,1);KD(x,y,r+1,0);KD(x,y,r,1);KD(x,y,r-2,KP_A);
    KA(x,y,r-1,162,244,2,1);KT(x-r/2,y+r/2,x+r/2,y-r/2,2,1);
}
/* Sagged bell wire. Outline against light and shadow. */
static void kp_wire(uint8_t *fb,int x,int y,int u,int v,int sag,int w){
    for(int j=0;j<2;j++){
        int px=x,py=y-j;
        for(int i=1;i<=30;i++){
            int nx=x+(u-x)*i/30,ny=y+(v-y)*i/30+sag*i*(30-i)/225-j;
            KT(px,py,nx,ny,j?1:w,j?0:1);px=nx;py=ny;
        }
    }
}
static void kp_mote(uint8_t *fb,int seed,int x0,int y0,int w,int h,int n){
    for(int i=0;i<n;i++){
        int x=x0+kp_rand(seed,i,w),y=y0+kp_rand(i,7*seed+4,h);
        KL(x,y,x+kp_rand(i,1,3),y-1,0);
        if(!(i%31)){KL(x-3,y,x+3,y,0);KL(x,y-4,x,y+4,0);}
    }
}
/* A folded tenement. The roof pitches and window populations persist. */
static void kp_house(uint8_t *fb,int x,int y,int w,int h,int id){
    int z=y-h,r=w/3,t=kp_rand(id,2,5),cell=w>32?10:7;
    KR(x-r-2,z-2,x+w+2,y+2,1);KR(x-r,z,x-1,y,KP_B);KR(x,z,x+w,y,KP_C);
    KP(KP_S,{x-r,z},{x+w,z},{x+w,z+3},{x+1,z+9},{x-r,z+12});
    KL(x-r,z,x-r,y,0);KL(x,z,x,y,1);
    for(int j=z+7;j<y-6;j+=cell+3){
        for(int i=x+3;i<x+w-4;i+=cell){
            int k=kp_rand(i+j,id,5);KR(i,j,i+cell/2,j+cell-3,k==0?KP_S:1);
            if(k==1)KR(i+1,j+1,i+cell/2-1,j+cell-5,0);
            if(k==3)KL(i-1,j+cell-2,i+cell/2+1,j+cell-2,1);
        }
        KL(x-r+3,j,x-3,j,0);KR(x-r+3,j+1,x-3,j+5,1);
    }
    KR(x-r-3,z-4,x+w+3,z,1);KL(x-r-3,z,x+w+3,z,0);
    if(t<3){
        int b=z-w*(t==1?2:1)/2,c=x+w/3;
        KP(1,{x-r-3,z-4},{c,b-3},{x+w+4,z-4});KL(x-r-3,z-4,c,b-3,0);KL(c,b-3,x+w+4,z-4,0);
        KP(KP_A,{x-r,z-5},{c,b},{x,z-5});
        for(int i=x+5;i<x+w;i+=5)KL(i,z-5,c,b+2,0);
        KL(c,b-3,c,b-16,0);KD(c,b-16,2,0);
    }else{
        KR(x+2,z-14,x+w/3+2,z-4,KP_A);KR(x+1,z-16,x+w/3+4,z-13,0);
        if(t==4)for(int i=x+w/2;i<x+w;i+=6)KL(i,z-20,i,z-3,0);
    }
    KL(x+w-2,z+1,x+w-2,y,1);KR(x-r-2,y-1,x+w+3,y+2,1);KL(x-r-1,y,x+w+2,y,0);
}
static void kp_seat(uint8_t *fb,int x,int y,int k,int mark);
/* The shelf sits behind the writing hand. Keep the near feather on its
 * original side of the matte and the far buildings above the desk. */
static void kp_desk(uint8_t *fb,int p,int seed){
    folio(fb,101,99,16,688,0);
    KP(1,{420,0},{800,0},{800,324},{488,323},{456,261},{418,231});
    for(int i=0;i<390;i++){
        int x=426+kp_rand(i,7,380),y=kp_rand(3,i,277);
        if(y>206&&x<513)continue;
        KL(x,y,x,y+kp_rand(i,1,63),kp_rand(i,14,9)>0);
    }
    KP(1,{449,253},{470,254},{505,332},{488,339},{475,305},{466,275});
    for(int i=0;i<3;i++){
        int x=418+i*157;
        KR(x,0,x+9,217,KP_D);KL(x+3,0,x+3,208,0);KL(x+8,0,x+8,212,0);
        for(int y=33;y<230;y+=81)kp_rivet(fb,x+6,y,4);
    }
    kp_wire(fb,421,-45,813,20,55,5);kp_wire(fb,419,-39,815,11,76,3);
    kp_wire(fb,461,-22,738,-95,130,4);
    kp_mote(fb,seed,434,10,366,217,248);
    /* Pinned working drawings. */
    for(int j=0;j<2;j++){
        int x=438+80*j,y=70-7*j;
        KP(1,{x-3,y},{x+79,y-13},{x+93,y+99},{x+13,y+109});
        KP(j?KP_C:KP_A,{x,y},{x+76,y-11},{x+90,y+95},{x+14,y+107});
        for(int i=0;i<4;i++)KL(x+7,y+7+i*3,x+35+kp_rand(j,i,34),y+i*3,1);
        for(int i=0;i<=p+3;i++){
            int a=x+18+kp_rand(i+j,seed,44),b=y+37+kp_rand(seed,i+j,51);
            kas_rect(fb,a-5,b-7,a+7,b+3,1);KL(x+35,y+40,a,b,1);KD(a,b,2,1);
        }
        KL(x+17,y+94,x+84,y+85,1);kp_rivet(fb,x+36,y-4,5);
    }
    /* Work light and the model's raised board. */
    KT(707,0,707,52,8,0);KL(707,0,707,52,1);
    KR(687,45,727,61,1);kas_rect(fb,687,45,727,61,0);
    for(int i=49;i<62;i+=4)KL(689,i,725,i,0);
    KP(1,{683,59},{730,59},{792,103},{618,103});
    KP(KP_A,{685,59},{700,59},{669,99},{625,99});
    for(int i=631;i<786;i+=7)KL(707+(i-707)/4,62,i,99,0);
    KE(706,104,92,14,1);kas_ellipse(fb,706,104,91,14,0);KE(706,107,83,9,KP_S);
    KD(705,108,20,1);KD(705,108,18,0);KE(705,106,73,5,0);
    KP(KP_A,{484,291},{756,277},{812,296},{811,322},{506,333});
    KP(1,{488,307},{800,297},{800,339},{505,347});
    KT(488,308,799,298,3,0);KL(495,319,799,309,0);KT(514,341,799,334,3,0);
    for(int i=509;i<800;i+=6)KL(i,319-(i-500)/30,i,323-(i-500)/30+(i%30<6?7:0),0);
    for(int i=0;i<11;i++){
        int x=504+27*i;
        if(i<p*2)kp_house(fb,x,289-i,23,25+kp_rand(seed,i,57),seed+4*i);
        else {KT(x,287,x,262,4,1);KL(x-1,287,x-1,262,0);}
    }
    if(p>=2)kp_house(fb,560,297,47,91,seed+899);
    if(p>=3)kp_house(fb,671,292,38,115,seed+761);
    if(p>=4)kp_house(fb,743,294,39,82,seed+112);
    if(p>=5){
        kp_wire(fb,579,200,686,194,40,5);kp_wire(fb,696,211,779,223,24,4);
        KD(688,195,16,1);KC(688,195,14,0);KC(688,195,12,0);KD(687,194,7,0);
    }
    if(p==6){
        KE(628,298,32,5,1);
        KP(KP_C,{603,251},{654,251},{654,297},{603,297});
        kp_seat(fb,616,278,2,0);
    }
    /* The second page is a thumbnail crop of the streets, marked in pencil. */
    for(int i=0;i<4+p;i++){
        int x=258+i*10,y=449+kp_rand(i,seed,7);
        for(int j=0;j<5;j++)KL(x,y+2*j,x+6,y+2*j-3,1);
        if(i%3==0)KL(x+7,y-5,x+7,y+8,1);
    }
    /* The graphite trail follows the page under the nib. */
    int a=499,b=417;
    for(int i=0;i<5+p*4;i++){
        int x=a-3-kp_rand(i,seed,3),y=421+kp_rand(seed,i,32);if(x<384)break;
        KL(a,b,x,b,1);KL(x,b,x,y,1);
        if(i%5==0){KD(x,y,4,1);KD(x,y,2,0);}
        a=x;b=y;
    }
}
/* Her instrument. The receiver floats behind the hand, the sprung key
 * underneath her index finger, the coding wheel below its own counter. */
static void kp_tap(uint8_t *fb,int p,int seed){
    folio(fb,217,0,12,765,0);
    KP(1,{585,203},{639,121},{800,124},{800,480},{755,480},{325,392},{399,392},{528,297},{547,256});
    KR(518,0,799,209,1);
    kp_mote(fb,seed,523,0,272,188,107);
    KR(518,206,570,226,1);
    /* Cloth-bound wires, brass gauge housing. */
    kp_wire(fb,531,-3,771,23,98,7);kp_wire(fb,572,-18,739,70,104,3);
    kp_wire(fb,554,-54,662,231,42,5);
    KR(573,200,798,328,KP_D);kas_rect(fb,573,200,799,329,0);
    for(int x=579;x<799;x+=10)KL(x,209,x,321,0);
    int cx=682,cy=130;
    KD(cx+4,cy+4,116,1);
    for(int j=0;j<5;j++)KC(cx,cy,116-3*j,0);
    for(int j=0;j<256;j+=2){
        int a=kas_icos(j),b=kas_isin(j);
        KL(cx+a*111/1024,cy+b*111/1024,cx+a*102/1024,cy+b*102/1024,0);
        if(!(j%32))kp_rivet(fb,cx+a*110/1024,cy+b*110/1024,6);
    }
    KD(cx,cy,97,KP_C);KC(cx,cy,94,1);
    KD(cx,cy,89,1);KD(cx,cy,87,KP_A);
    KD(cx,cy,78,0);
    KA(cx,cy,76,-22,150,2,1);KA(cx,cy,67,-22,150,1,1);
    for(int i=-20;i<=150;i+=2){
        int a=kas_icos(i),b=kas_isin(i),r=i%10?70:59;
        KT(cx+a*75/1024,cy-b*75/1024,cx+a*r/1024,cy-b*r/1024,i%10?1:3,1);
        if(!(i%20))KD(cx+a*52/1024,cy-b*52/1024,3,1);
    }
    /* The needle responds to the work itself, never the expected answer. */
    int u=135-(p*19+seed%13),x=cx+kas_icos(u)*75/1024,y=cy-kas_isin(u)*75/1024;
    kas_line_taper(fb,cx+3,cy+11,x+2,y+4,6,2,KP_A);
    kas_line_taper(fb,cx,cy+9,x,y,7,1,1);
    KD(cx,cy+10,14,1);kp_rivet(fb,cx,cy+9,8);
    KR(632,164,732,191,1);
    for(int i=0;i<6;i++){
        int xx=642+16*i;
        kas_rect(fb,xx-6,168,xx+6,186,0);
        if(i<p)KR(xx-3,171,xx+3,183,0);
        else KL(xx-2,177,xx+2,177,0);
    }
    KA(cx,cy,83,77,119,3,0);KA(cx,cy,97,32,69,1,0);
    /* Hollow sound chamber, relief and the little circular louvers. */
    KP(0,{392,398},{589,290},{800,309},{800,480},{767,480});
    KP(KP_D,{397,398},{589,292},{800,312},{800,478},{768,477});
    KP(1,{411,398},{584,311},{800,325},{800,476},{772,476});
    KT(487,362,800,397,8,0);KT(465,372,800,413,4,0);KT(523,344,800,367,4,0);
    for(int j=0;j<4;j++){
        int xx=576+63*j,yy=424+9*j;
        KD(xx,yy,29,1);KC(xx,yy,27,0);KC(xx,yy,24,0);
        for(int d=-18;d<=18;d+=6){
            int hh=(int)kas_isqrt((unsigned)(435-d*d));
            KT(xx-hh,yy+d,xx+hh,yy+d,3,0);
        }
    }
    /* Wound coils sit on the base. */
    for(int j=1;j>=0;j--){
        int a=645+j*86,b=347+10*j;
        KE(a,b+3,46,17,1);kas_ellipse(fb,a,b,46,15,0);
        for(int k=0;k<15;k++){
            int r=(k==0||k==14)?43:34,d=b-k*5;
            KE(a,d,r,13,1);kas_ellipse(fb,a,d,r,13,0);
            KT(a-21,d+9,a-13,d+11,3,0);KL(a+13,d+11,a+16,d+10,0);
        }
        KE(a,b-70,36,10,KP_A);KE(a,b-71,24,8,1);
        KR(a-14,b-97,a+14,b-72,1);
        for(int k=-14;k<=13;k+=4)KL(a+k,b-95,a+k,b-73,0);
        KE(a,b-96,16,6,1);kas_ellipse(fb,a,b-96,16,6,0);
        KT(a-10,b-95,a+10,b-97,2,0);
    }
    /* Moving lever and black ebonite button. */
    KT(551,303,748,326,17,1);KT(551,303,748,326,13,0);KT(551,305,748,328,7,1);
    KP(1,{577,358},{590,305},{607,307},{620,361});KT(577,358,590,305,4,0);
    KT(607,307,620,361,4,0);kp_rivet(fb,598,309,13);
    KR(538,258,555,313,1);KT(539,273,539,310,3,0);KT(549,279,549,309,2,0);
    KT(556,288,566,340,6,1);KT(556,288,566,340,3,0);
    for(int i=0;i<7;i++)kas_ellipse(fb,564,323+i*5,13,4,0);
    int d=p%2?1:6;
    KE(546,271-d,29,10,1);kas_ellipse(fb,546,271-d,28,10,0);
    KE(546,264-d,30,10,1);kas_ellipse(fb,546,264-d,30,10,0);
    KT(526,262-d,546,260-d,3,0);KL(537,268-d,563,266-d,0);
    /* Tape unwinds over the front edge. Its scratches are an arbitrary
     * sample of noise at this particular address. */
    KP(1,{359,403},{425,375},{513,388},{487,425});
    KP(KP_A,{365,404},{424,378},{506,389},{487,424});
    KT(388,403,482,417,10,1);KT(389,400,481,414,3,0);
    int n=p*10+9;
    for(int i=0;i<n;i++){
        int xx=402-i/5-i*i/66,yy=406+i,off=kas_isin(i*3)/198;
        KT(xx-1,yy+2,xx+67,yy+12+off,3,1);
        KT(xx,yy,xx+63,yy+10+off,3,0);
        if(!(i%6)){KD(xx+5,yy,2,1);KD(xx+59,yy+10+off,2,1);}
        if(i%4==1){
            int dx=kp_rand(seed,i,25)+12;
            KT(xx+dx,yy+dx/6,xx+dx+kp_rand(seed,i+1,15),yy+dx/6+2+off/2,3,1);
        }
    }
    kp_wire(fb,728,315,814,192,67,7);kp_wire(fb,746,330,813,217,63,4);
}
/* A lit interior seen through the wall. A second horizon is built inside
 * the sight glass, piece by piece, then a chair interrupts the panorama. */
static void kp_seat(uint8_t *fb,int x,int y,int k,int mark){
    /* Coordinates in halves or quarters. x,y is the front left of the seat. */
#define QX(a) (x+(a)*k/8)
#define QY(a) (y+(a)*k/8)
#define QL(a,b,c,d,w,col) KT(QX(a),QY(b),QX(c),QY(d),1+(w)*k/8,col)
    QL(0,0,-7,71,8,1);QL(56,7,61,80,8,1);
    QL(46,-17,49,45,8,1);QL(99,-10,106,54,8,1);
    QL(-4,48,59,57,4,1);QL(59,54,105,35,4,1);QL(47,29,104,34,4,1);QL(-5,34,48,20,5,1);
    QL(2,1,-2,66,1,0);QL(58,13,61,74,1,0);QL(101,-4,106,46,1,0);
    KP(1,{QX(-8),QY(-7)},{QX(39),QY(-32)},{QX(108),QY(-23)},{QX(108),QY(-10)},
         {QX(58),QY(13)},{QX(-8),QY(5)});
    QL(-3,-6,57,1,2,0);QL(58,1,104,-19,1,0);QL(-2,-4,37,-26,1,0);
    QL(55,4,55,11,1,0);QL(60,4,92,-8,1,0);
    for(int j=0;j<2;j++){
        int a=j*56,b=j*7;
        QL(a,b,a+1,b-51,9,1);QL(a+1,b-51,a-7,b-109,10,1);
        QL(a+2,b-9,a+3,b-54,1,0);QL(a+3,b-57,a-4,b-104,1,0);
        KD(QX(a-7),QY(b-109),1+8*k/8,1);KD(QX(a-5),QY(b-113),1+2*k/8,0);
    }
    for(int i=1;i<5;i++)QL(i*11,i-4,i*11-3,i-83,4,1);
    KP(1,{QX(-8),QY(-103)},{QX(53),QY(-96)},{QX(56),QY(-68)},{QX(-4),QY(-75)});
    QL(-2,-101,49,-95,1,0);QL(4,-76,50,-71,1,0);QL(4,-36,51,-29,5,1);
    if(mark)kas_text(fb,x+5,y-95,"YOU",-1,2,0,KAS_TEXT_PLAIN,9);
#undef QX
#undef QY
#undef QL
}
static void kp_glass(uint8_t *fb,int p,int seed){
    folio(fb,276,0,0,800,1);
    KR(0,0,411,395,1);
    int x=211,y=210;
    KD(x,y,215,1);KC(x,y,218,0);KC(x,y,215,0);KC(x,y,206,0);
    for(int i=0;i<256;i++){
        int a=kas_icos(i),b=kas_isin(i),r=i%4?210:205;
        KL(x+213*a/1024,y+213*b/1024,x+r*a/1024,y+r*b/1024,0);
        if(i%16==0)kp_rivet(fb,x+196*a/1024,y+196*b/1024,8);
    }
    KC(x,y,183,0);KC(x,y,179,0);KC(x,y,175,0);
    for(int j=0;j<160;j++){
        int u=kp_rand(j,1,355)+31,v=kp_rand(j,12,357)+30;
        if((u-x)*(u-x)+(v-y)*(v-y)<163*163)KL(u,v,u+1,v,0);
    }
    /* The windows light in the same pattern as the folded houses. */
    KD(x-13,y-26,108,KP_C);KD(x-13,y-26,107,0);
    for(int j=0;j<140;j++){
        int h=kp_rand(j,13,195)+57,a=kp_rand(j,46,40)+42;
        int w=kp_rand(j,seed,100)+3;
        if(j%3)a+=196;
        KL(a,h,a+w,h,kp_rand(j,148,6)?0:1);
    }
    /* Paper swifts. Each fold is a second silhouette in the glass, one
     * fewer whenever she takes a wing apart to make a house. */
    int count=5-p;
    for(int j=count-1;j>=0;j--){
        int a=143+19*p+36*j-(j>2?9:0)+kp_rand(seed,3*j,10),b=146+kp_rand(seed,j,12)-23*(j%2)+10*(j/2);
        int r=j?14-2*j:24;
        KP(1,{a-2*r,b-r},{a,b-r/3},{a+r,b-r},{a+r/2,b},{a+r,b+r/4},{a,b+r/3},{a-r/2,b+r},{a-r/3,b});
        KL(a-2*r,b-r,a,b,0);KL(a-r/2,b+r,a+r/2,b-r/3,0);
        if(!j){KL(a,b-r/3,a-r/2,b+r,0);KL(a+r/2,b-r/7,a+r,b+r/4,0);}
    }
    for(int j=0;j<8;j++){
        int a=77+j*37,b=265+kp_rand(seed,j,14);
        if(j<p)kp_house(fb,a,b,26,46+kp_rand(seed,j,62),seed+4*j);
    }
    if(p>=3){
        kp_wire(fb,80,169,339,202,42,4);kp_wire(fb,78,156,340,202,53,3);
        KT(80,153,80,290,8,1);KT(78,152,78,290,2,0);
        KT(339,171,339,290,8,1);KT(337,171,337,290,2,0);
    }
    for(int j=0;j<122;j++){
        int v=j+248,b=v-y,rad=b<166?(int)kas_isqrt((unsigned)(166*166-b*b)):0;
        if(!rad)continue;
        kas_hspan(fb,x-rad,x+rad,v,1);
        int u=kp_rand(v,242,rad+1)-rad/2+x;
        if(j%4!=1)kas_hspan(fb,u-rad/4,u+rad/5,v,0);
        if(j%3)kas_hspan(fb,x-rad,x-rad+kp_rand(v,seed,rad/3+1),v,0);
    }
    if(p>=5){
        /* A bright shaft of projected paper light collects on the stool. */
        KP(KP_S,{182,79},{237,79},{318,300},{117,300});
        KE(216,300,100,23,KP_C);
        KT(208,38,208,64,6,1);KL(207,40,207,52,0);
        KR(198,52,219,63,1);KP(1,{194,61},{222,61},{248,83},{171,83});
        KL(171,83,194,61,0);KL(194,61,222,61,0);KL(222,61,248,83,0);
        KT(188,80,205,63,2,0);KE(209,83,37,6,1);KE(209,84,29,4,0);
        KD(208,89,8,1);KD(208,89,7,0);
        if(p==6){KE(229,293,63,12,KP_B);kp_seat(fb,177,236,8,1);}
    }
    /* Condensation and two reflected arcs. */
    for(int i=0;i<32;i++){
        int a=kp_rand(i,seed,256),b=126+kp_rand(i,199,41),r=kp_rand(i,275,4)+1;
        int xx=x+kas_icos(a)*b/1024,yy=y+kas_isin(a)*b/1024;
        KD(xx,yy,r,1);KD(xx-1,yy-1,r/2,0);KL(xx,yy-r,xx,yy-r-6,0);
    }
    KA(x,y,171,78,148,4,0);KA(x,y,164,90,127,2,0);KA(x,y,157,97,113,1,0);
    KA(x,y,172,195,242,3,0);KA(x,y,166,201,234,1,0);
    /* Hinged frame barely catches the edge of the light. */
    KR(404,0,426,106,1);KR(395,312,422,401,1);
    for(int i=0;i<3;i++){
        int a=405+i*8;
        KL(a,0,a,74+14*i,0);KL(a-9,329-i*10,a-9,391,0);
    }
    kp_rivet(fb,413,22,6);kp_rivet(fb,404,368,6);
    /* Slanted shadows from the lamp across the near table. */
    kp_mote(fb,seed,10,419,254,58,54);
    for(int j=0;j<14;j++){
        int a=kp_rand(j,seed,199)-50,v=408+kp_rand(j,12,72);
        KL(a,v,a+90,v+3,0);
    }
}
static void il_think(uint8_t *fb,int pose,int progress,int seed){
    if(!pose)kp_desk(fb,progress,seed);
    else if(pose==1)kp_tap(fb,progress,seed);
    else kp_glass(fb,progress,seed);
}
#undef KL
#undef KP_P
#undef KP
#undef KT
#undef KR
#undef KD
#undef KC
#undef KE
#undef KA
