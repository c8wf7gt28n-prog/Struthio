/* Kas's table. The canal follows the cut edges of the folded streets.
   Screen-space drawing throughout so the same burin works on the three
   different scales. The room seed fixes every scrap, scratch and window. */
enum { DM_CHIP=KAS_PAT_CONCRETE, DM_TIN=KAS_PAT(KAS_PAT_GREY,24),
       DM_NIGHT=KAS_PAT(KAS_PAT_GREY,54),DM_WOOD=KAS_PAT_DARK,
       DM_SLATE=KAS_PAT(KAS_PAT_SHADOW,2) };
#define DM_P(c,...) do{const kas_pt p_[]={__VA_ARGS__};kas_poly_fill(fb,p_,(int)(sizeof p_/sizeof *p_),c);kas_poly(fb,p_,(int)(sizeof p_/sizeof *p_),1);}while(0)
#define DM_L(...) kas_line(fb,__VA_ARGS__)
#define DM_B(...) kas_rect_fill(fb,__VA_ARGS__)
#define DM_R(...) kas_rect(fb,__VA_ARGS__)
#define DM_F(...) kas_line_thick(fb,__VA_ARGS__)
#define DM_T(...) kas_line_taper(fb,__VA_ARGS__)
#define DM_O(...) kas_disc(fb,__VA_ARGS__)
#define DM_C(...) kas_circle(fb,__VA_ARGS__)
#define DM_E(...) kas_ellipse_fill(fb,__VA_ARGS__)
#define DM_A(...) kas_arc(fb,__VA_ARGS__)
static int dm_r(int a,int b,int n){return (int)(kas_hash2(a,b)%(unsigned)n);}
static void dm_planks(uint8_t *fb,int start,int seed){
    for(int y=start;y<480;y+=51){
        DM_B(0,y,799,y+3,1);
        for(int i=0;i<212;i++){
            int x=dm_r(y+i,seed,945)-145,u=y+5+dm_r(i,seed+y,44),l=9+dm_r(x,u,131);
            int m=dm_r(y,x,3)-1,c=i%7!=0;
            DM_L(x,u,x+l/2,u+m,c);DM_L(x+l/2,u+m,x+l,u,c);
        }
        int k=dm_r(y,seed,790);
        for(int i=1;i<6;i++)kas_ellipse(fb,k,y+22,i*7,i*2,i!=4);
    }
}
static void dm_pin(uint8_t *fb,int x,int y,int r){
    DM_O(x+2,y+2,r+2,1);DM_O(x,y,r+1,1);DM_O(x,y,r,DM_SLATE);
    DM_A(x,y,r-1,22,118,2,0);DM_F(x-r/2,y+r/2,x+r/2,y-r/2,2,1);
}
/* Isometric piers. A unit rise on the cut stock equals two along a fold. */
static void dm_box(uint8_t *fb,int x,int y,int a,int b,int h,int top,int front,int side){
    DM_P(front,{x,y},{x-a,y-a/2},{x-a,y-a/2-h},{x,y-h});
    DM_P(side,{x,y},{x+b,y-b/2},{x+b,y-b/2-h},{x,y-h});
    DM_P(top,{x,y-h},{x-a,y-a/2-h},{x+b-a,y-(a+b)/2-h},{x+b,y-b/2-h});
    DM_L(x+1,y-h+1,x+b-1,y-h-b/2+1,0);
    DM_L(x+1,y-h+2,x+1,y-1,0);
}
static void dm_house(uint8_t *fb,int x,int y,int h,int w,int k){
    int z=y-h,d=2*w/3;
    dm_box(fb,x,y,w,d,h,0,DM_CHIP,1);
    for(int j=5;j<w-3;j+=8){
        for(int i=6;i<h-4;i+=13){
            int a=x-j,b=y-i-j/2;
            DM_B(a-3,b-6,a+1,b,1);
            DM_L(a-4,b-7,a+2,b-4,1);
            if(dm_r(a,b+k,3))DM_L(a-1,b-5,a-1,b-2,0);
        }
    }
    for(int i=6;i<h-4;i+=13)for(int j=6;j<d-3;j+=8){
        int a=x+j,b=y-i-j/2;
        if(dm_r(a,b+k,3))DM_B(a-1,b-6,a+1,b-1,0);
    }
    DM_P(DM_CHIP,{x-w,y-w/2-h},{x-w/2,z-w},{x,z});
    DM_O(x-w/2,z-w/2,3,1);DM_O(x-w/2,z-w/2,1,0);
    DM_P(DM_SLATE,{x-w/2,z-w},{x+d-w/2,z-w-d/2},{x+d+2,z-d/2},{x+2,z+1});
    for(int j=4;j<w;j+=4)DM_L(x-w/2+j/2,z-w+j,x+d-w/2+j/2,z-w+j-d/2,1);
    DM_F(x-w/2,z-w,x+d-w/2,z-w-d/2,3,1);
    DM_L(x-w/2,z-w-1,x+d-w/2,z-w-d/2-1,0);
    DM_L(x-w/2,z-w-1,x-w-2,z-w/2,0);
    DM_L(x-w/2,z-w,x-w-2,z-w/2+2,1);
    DM_L(x+1,z-1,x+d+1,z-d/2-1,0);
    if(k&1)dm_box(fb,x+d-4,z-d/2-8,5,4,17,0,0,1);
}
static void dm_tower(uint8_t *fb,int x,int y,int h,int w,int seed){
    int a=y-h;
    dm_box(fb,x,y,w,w,h,0,DM_CHIP,DM_WOOD);
    for(int j=6;j<w-3;j+=6){
        int b=y-j/2;
        DM_L(x-j,b-9,x-j,b-h+3,1);
        DM_L(x+j,b-6,x+j,b-h+3,0);
    }
    for(int t=y-13;t>=a+10;t-=24)dm_box(fb,x,t,w+3,w+3,4,DM_TIN,0,1);
    dm_box(fb,x,a+9,w+4,w+4,12,0,DM_SLATE,1);
    dm_box(fb,x,a,w,w,w,0,0,1);
    for(int j=5;j<w-3;j+=6){DM_L(x+j,a-j/2-3,x+j,a-j/2-w+3,0);}
    int u=x-w/2,v=a-w*3/4,r=w/2-2;
    DM_O(u,v,r+3,1);DM_O(u,v,r,0);DM_C(u,v,r-2,1);
    for(int j=0;j<12;j++){
        int i=j*256/12;
        DM_L(u+kas_icos(i)*(r-4)/1024,v+kas_isin(i)*(r-4)/1024,u+kas_icos(i)*r/1024,v+kas_isin(i)*r/1024,1);
    }
    DM_L(u,v,u-2,v-r+3,1);DM_F(u,v,u+(seed%3==1?-1:1)*r/2,v+2,2,1);
    dm_box(fb,x,a-w+3,w+4,w+4,4,0,0,1);
    int t=a-w-1,tip=t-2*w;
    DM_P(DM_SLATE,{x-w-3,t-w/2},{x,t},{x,tip});
    DM_P(1,{x+w+3,t-w/2},{x,t},{x,tip});
    DM_L(x+1,tip,x+1,t-1,0);
    for(int i=2;i<w;i+=6)DM_L(x,tip,x-i,t-i/2,1);
    DM_L(x-w-3,t-w/2,x-1,tip,0);DM_L(x+1,tip,x+w+3,t-w/2,0);
    DM_F(x,tip-12,x,tip+2,3,1);DM_L(x,tip-12,x,tip+4,0);
    DM_O(x,tip,5,1);DM_O(x-1,tip-1,3,0);
}
static void dm_bridge(uint8_t *fb,int x,int y){
    for(int i=0;i<2;i++){
        int k=x+25*i,t=y+12*i;
        DM_P(1,{k-46,t+24},{k-46,t+10},{k-5,t-26},{k+46,t-36},{k+46,t-22},{k+25,t-10},{k+19,t-16},{k+8,t-15},{k-12,t-6},{k-25,t+14});
        DM_L(k-25,t+13,k-12,t-6,0);DM_L(k-12,t-6,k+8,t-15,0);
        DM_L(k+8,t-15,k+19,t-16,0);DM_L(k+19,t-16,k+25,t-10,0);
    }
    for(int i=0;i<92;i+=4){
        int h=y+13-i/2-(i<46?i:92-i)/3;
        DM_P(0,{x-46+i,h},{x-42+i,h-1},{x-17+i,h+11},{x-21+i,h+12});
    }
    for(int j=0;j<=1;j++){
        int k=x+25*j-46,t=y+12*j+13;
        for(int i=0;i<=92;i+=4){
            int u=t-i/2-(i<46?i:92-i)/3;
            DM_L(k+i,u-13,k+i,u,1);
        }
        DM_F(k,t-13,k+46,t-51,3,1);DM_F(k+46,t-51,k+92,t-59,3,1);
        DM_L(k,t-14,k+46,t-52,0);DM_L(k+46,t-52,k+92,t-60,0);
    }
}
static void dm_wide(uint8_t *fb,int stage,int seed){
    kas_clear(fb,1);
    for(int j=0;j<40;j++){
        int x=dm_r(j,seed,800),y=dm_r(x,j,130);
        DM_B(x,y,x+dm_r(j,x,26),146,DM_WOOD);DM_L(x,y,x,149,0);
    }
    DM_B(0,146,799,160,DM_WOOD);DM_L(0,147,799,147,0);
    DM_B(0,153,799,479,DM_NIGHT);dm_planks(fb,153,seed);
    DM_P(DM_TIN,{74,14},{198,6},{727,479},{-122,479});
    for(int j=0;j<150;j++){int x=dm_r(j,seed,557),y=dm_r(j,4,271);DM_L(x,y,x+12,y-1,dm_r(j,seed,2));}
    for(int x=0;x<225;x+=32){
        int w=dm_r(x,5,67);
        DM_L(518+x,-4,531+x,42+w,0);DM_L(531+x,42+w,584+x,108+w,0);
        DM_L(523+x,-4,535+x,42+w,0);
    }
    /* Enamel shade and warm bulb. */
    DM_E(115,30,41,39,0);
    DM_P(1,{7,-3},{192,-3},{225,28},{197,36},{80,50},{-8,43});
    DM_E(103,36,121,15,0);DM_E(104,35,112,12,1);
    DM_E(112,45,45,19,0);DM_E(105,35,90,7,0);
    DM_L(0,9,195,-2,0);
    kas_dim_pool(fb,193,114,69,542,54);
    /* A tiny island of paper work, the reflection of the lamp on a laid
       blade and an upended box of matches at the far edge. */
    dm_box(fb,684,184,44,56,22,DM_TIN,DM_CHIP,1);
    dm_box(fb,710,171,38,47,15,DM_CHIP,DM_SLATE,1);
    for(int i=0;i<9;i++){
        int y=161+dm_r(i,seed,21),x=723+dm_r(i,seed,15);
        DM_T(x,y,x+49,y+11,2,3,0);
        DM_O(x+49,y+11,4,1);DM_O(x+49,y+10,2,0);
    }
    DM_P(0,{15,215},{84,158},{164,154},{109,182});
    DM_L(15,215,150,158,1);
    DM_P(DM_SLATE,{84,163},{131,182},{163,155},{98,149});
    DM_O(128,155,4,1);DM_O(127,154,2,0);
    /* Corrugated stock, apron and the original pencil scoring. */
    dm_box(fb,389,476,374,374,27,DM_CHIP,DM_TIN,1);
    for(int i=2;i<373;i+=5){
        DM_L(389-i,452-i/2,387-i,466-i/2,1);
        DM_L(389+i,453-i/2,389+i,458-i/2,0);
    }
    for(int i=8;i<374;i+=4){
        int col=(i%32==0)?1:0;
        kas_line_dash(fb,389-i,448-i/2,749-i,268-i/2,4,4,col);
        kas_line_dash(fb,389+i,448-i/2,29+i,268-i/2,4,4,col);
    }
    if(stage>=1){
        DM_P(1,{45,260},{389,89},{735,261},{389,433});
        for(int j=0;j<400;j++){
            int x=dm_r(j,33,650)-325,y=dm_r(j,86,300)-150;
            if((x<0?-x:x)+(y<0?-2*y:2*y)<318)DM_L(x+379,y+260,x+391,y+260,0);
        }
        dm_box(fb,389,234,138,138,12,DM_CHIP,DM_SLATE,1);
        dm_box(fb,219,317,133,129,13,DM_CHIP,DM_TIN,1);
        dm_box(fb,558,321,137,139,13,DM_CHIP,DM_SLATE,1);
        dm_box(fb,389,411,140,140,12,DM_CHIP,DM_SLATE,1);
        if(stage>=4)for(int i=0;i<26;i++){
            int x=310+i*4,v=322-i*2;
            DM_L(x+7,v+19,x+31,v+31,1);
        }
    }
    if(!stage){
        /* First tracing of the cut plan and her three pinholes. */
        for(int j=0;j<3;j++){
            int x=190+j*157,y=235+j*21;
            DM_L(x,y,x+52,y+9,1);DM_L(x,y,x,y-35,1);
            DM_O(x,y-38,7,1);DM_O(x-2,y-40,2,0);
            DM_O(x,y,3,1);DM_L(x,y-36,x+64,y-70,1);
        }
        for(int j=0;j<2;j++) {
            int x=192+j*157,y=199+j*21;
            DM_L(x,y,x+156,y+21,1);
        }
        DM_P(DM_SLATE,{313,347},{388,317},{464,347},{398,381});
        DM_P(0,{313,340},{386,309},{456,342},{388,374});
        for(int j=0;j<6;j++)DM_L(342+j*7,339+j*4,383+j*7,320+j*4,1);
    }
    if(stage>=2){
        DM_P(DM_SLATE,{460,174},{507,170},{401,217},{346,193});
        DM_P(DM_SLATE,{533,190},{583,205},{673,241},{620,256});
        DM_P(DM_SLATE,{116,227},{213,180},{297,214},{193,276});
        for(int i=-3;i<=3;i++){
            int d=i<0?-i:i;
            dm_house(fb,384+i*29,153+d*15,25+dm_r(i,seed,21),24,seed+i);
        }
        for(int i=0;i<4;i++)dm_house(fb,544+i*31,208+i*16,29+dm_r(i,seed+4,40),30,i);
        for(int i=0;i<4;i++)dm_house(fb,163+i*37,239-i*15,30+dm_r(i,seed+7,34),31,i);
    }
    if(stage>=3){
        dm_tower(fb,455,178,72,20,seed);
        dm_tower(fb,369,214,79,35,seed);
        dm_tower(fb,571,267,70+dm_r(123,seed,24),25,seed);
        for(int i=0;i<4;i++)dm_house(fb,122+30*i,251+15*i,23+dm_r(i,seed+2,28),25,i);
        for(int i=0;i<4;i++)dm_house(fb,240+25*i,289-13*i,29+dm_r(i,seed+3,36),23,i);
    }
    if(stage>=4){
        dm_bridge(fb,270,205);
        dm_bridge(fb,455,291);
        for(int i=0;i<3;i++)dm_house(fb,497+32*i,276+15*i,25+dm_r(i,seed+53,16),26,i);
        dm_tower(fb,189,271,91,28,seed);
        for(int i=0;i<3;i++)dm_house(fb,325+i*29,341-i*13,15+dm_r(i,seed+7,16),22,i);
        for(int i=0;i<12;i++)dm_box(fb,554+i*6,304-i*3,22,6,3+i*3,0,1,1);
        DM_F(554,287,620,222,3,1);DM_L(553,286,619,221,0);
        for(int i=0;i<12;i+=2)DM_F(554+6*i,287-6*i,554+6*i,302-6*i,2,1);
    }
    if(stage>=1){

        /* Slender moorings along the left bank. */
        for(int i=0;i<8;i++){
            int x=86+18*i,y=238+9*i;
            DM_F(x,y,x,y-17,3,1);DM_L(x,y-6,x,y-16,0);
            DM_L(x,y-15,x+18,y-6,1);
            DM_L(x,y-10,x+18,y-1,1);
        }
        for(int j=0;j<2;j++){
            int x=165+j*55,y=303+j*28;
            DM_P(0,{x-17,y-8},{x-2,y-5},{x+19,y+8},{x+4,y+5});
            DM_L(x-10,y-5,x+12,y+5,1);
        }
    }
    if(stage>=5){
        dm_box(fb,451,367,8,84,89,0,0,DM_SLATE);
        DM_P(1,{460,348},{460,282},{527,249},{527,314});
        DM_L(464,344,464,285,0);DM_L(464,285,523,256,0);
        DM_L(464,344,523,315,0);DM_L(523,255,523,315,0);
        DM_L(495,268,495,331,0);
    }
    if(stage>=6){
        DM_P(1,{400,366},{431,350},{475,345},{437,370},{399,378});
        for(int i=0;i<4;i++){
            int x=396+(i%2)*25+(i/2)*20,y=379+(i%2)*12-(i/2)*10;
            DM_F(x,y,x,y-21,5,1);DM_L(x-1,y,x-1,y-21,0);
        }
        dm_box(fb,420,371,26,23,6,0,DM_TIN,1);
        for(int i=0;i<2;i++)dm_box(fb,395+i*25,354+i*13,4,3,40,0,DM_CHIP,1);
        dm_box(fb,420,348,25,3,19,0,DM_CHIP,1);
        for(int j=0;j<3;j++)kas_text(fb,398+j*6,321+j*3,&"YOU"[j],1,1,1,KAS_TEXT_HAND,seed);
    }
    /* A spool and the tail of thread on the real table. */
    DM_E(711,430,77,20,1);DM_E(714,421,47,16,0);DM_E(714,418,46,14,1);
    DM_B(677,373,751,419,1);
    for(int j=0;j<41;j+=3)kas_ellipse(fb,714,375+j,36,10,0);
    DM_E(714,373,46,15,1);DM_E(714,370,46,15,0);DM_E(714,370,37,11,DM_SLATE);
    DM_E(714,370,13,5,1);
    for(int j=0;j<133;j++)DM_L(744-j,400+j/2+kas_isin(j*2)/85,743-j,400+(j+1)/2+kas_isin((j+1)*2)/85,0);
    for(int j=0;j<3;j++){
        int x=dm_r(j,seed,80),y=dm_r(j,8,29);
        DM_T(x,424+y,x+142,396+y,6,3,0);DM_L(x,425+y,x+142,397+y,1);
        dm_pin(fb,x,424+y,5);
    }
}
/* The observer's place. Each lath is cut from a different sort of offcut. */
static void dm_rail(uint8_t *fb,int x,int y,int u,int v,int thick){
    int horiz=u-x>v-y;
    DM_F(x+3,y+4,u+3,v+4,thick+6,1);
    DM_F(x,y,u,v,thick+2,0);DM_F(x,y,u,v,thick,1);
    DM_T(x,y,u,v,thick-2,thick-2,DM_WOOD);
    for(int i=-thick/2+2;i<thick/2-1;i+=2){
        int t=dm_r(i,y,25),r=dm_r(y,i,45)+42;
        int a=horiz?0:i,b=horiz?i:0;
        DM_L(x+a+(u-x)*t/100,y+b+(v-y)*t/100,
             x+a+(u-x)*r/100,y+b+(v-y)*r/100,dm_r(t,i,4)!=0);
    }
    int a=horiz?0:1-thick/2,b=horiz?1-thick/2:0;
    DM_F(x+a,y+b,u+a,v+b,2,0);
    DM_L(x+a+3,y+b+3,u+a+3,v+b+3,0);
}
static void dm_twine(uint8_t *fb,int x,int y,int n,int width){
    for(int i=0;i<n;i++){
        int r=dm_r(i,y,6);
        DM_F(x-width,y+i*4,x+width,y+i*4-r,4,1);
        DM_F(x-width,y+i*4,x+width,y+i*4-r,2,0);
    }
}
static void dm_lattice(uint8_t *fb,int stage,int seed){
    kas_clear(fb,1);
    DM_B(35,0,716,360,DM_WOOD);
    for(int j=0;j<240;j++){
        int x=dm_r(j,seed,704);
        int y=dm_r(seed,j,416)-60;
        DM_L(x,y,x+dm_r(x,y,3),y+dm_r(j,91,107),j%7!=0);
    }
    /* Lamination, seams and a folded gusset. */
    DM_P(DM_SLATE,{93,-1},{140,-1},{138,368},{101,372});
    for(int j=0;j<378;j+=6)DM_L(106,j,133,j+2,1);
    DM_P(DM_NIGHT,{139,-1},{176,-1},{163,373},{138,368});
    DM_L(142,-1,140,366,0);DM_L(145,-1,142,366,0);
    DM_L(697,-1,713,309,0);
    DM_P(DM_NIGHT,{0,346},{131,371},{701,277},{799,311},{799,479},{0,479});
    dm_planks(fb,378,seed);
    /* A patch of rising light across the card floor. */
    if(stage>=5){
        DM_P(DM_CHIP,{209,354},{642,280},{573,479},{0,479},{0,448});
        for(int i=0;i<4;i++){
            int x=153+i*108;
            DM_L(x,354-i*17,x-302+i*74,479,1);
        }
        for(int j=0;j<14;j++){
            int x=dm_r(j,seed,792),y=dm_r(seed,j,94)+375;
            DM_L(x,y,x+dm_r(x,y,255),y-31,1);
        }
        /* Black and white stock behind the hole. Buildings seen from the
           other side of the same clock. */
        DM_P(0,{205,36},{640,-1},{643,276},{205,345});
        DM_P(DM_TIN,{205,36},{640,-1},{640,96},{204,198});
        DM_O(484,102,68,0);
        for(int j=0;j<32;j++){
            int x=213+13*j,y=137+dm_r(seed,j,113);
            DM_B(x,y,x+15,322-j*2,DM_SLATE);
            DM_L(x,y,x,322-j*2,1);
            DM_L(x+3,y,x+5,y-dm_r(j,seed,27),1);
        }
        dm_tower(fb,537,269,127,28,seed);
        dm_tower(fb,295,242,79,20,seed);
        for(int j=0;j<13;j++){
            int x=224+31*j;
            dm_house(fb,x,301-j*4,13+dm_r(j,seed,43),25,j);
        }
        for(int j=0;j<9;j++){
            int x=205+49*j;
            int y=261-j*7;
            DM_B(x,y,x+11,y+63,1);DM_O(x+6,y,7,1);
            DM_A(x+30,y+18,21,7,123,8,1);
        }
        DM_F(208,258,635,197,10,1);DM_L(208,256,635,195,0);
        for(int j=0;j<38;j++)DM_L(210+11*j,237-j*11/7,210+11*j,256-j*11/7,1);
        DM_F(210,238,633,178,3,1);
        DM_P(1,{204,325},{641,260},{641,286},{204,348});
        DM_P(DM_TIN,{205,36},{224,51},{224,320},{205,348});
        DM_P(1,{205,35},{641,-4},{640,24},{222,54});
        DM_P(DM_NIGHT,{636,21},{639,285},{615,283},{610,37});
        DM_P(0,{207,347},{224,321},{614,262},{645,283});
        DM_L(226,328,625,267,1);DM_L(213,343,639,280,1);
        DM_F(395,36,393,302,13,1);DM_F(396,36,394,302,2,0);
        DM_F(223,135,612,96,11,1);DM_L(223,137,612,98,0);
        DM_F(207,35,637,-5,2,0);
        DM_L(207,36,207,341,0);DM_L(641,0,647,281,0);
        DM_L(650,0,656,285,0);DM_L(200,353,654,285,0);
    }else{
        kas_line_dash(fb,205,36,640,0,9,7,0);
        kas_line_dash(fb,205,36,205,344,9,7,0);
        kas_line_dash(fb,205,344,640,277,9,7,0);
        kas_line_dash(fb,640,277,640,0,9,7,0);
        if(stage>=1)DM_F(205,36,205,344,3,0);
        if(stage>=2)DM_F(205,36,640,-1,4,0);
        if(stage>=3)DM_F(640,0,640,277,3,0);
        if(stage>=4)DM_P(0,{206,343},{638,252},{640,277});
        DM_P(DM_CHIP,{242,94},{365,78},{387,240},{261,254});
        DM_P(DM_TIN,{337,81},{365,78},{370,108});
        dm_pin(fb,288,91,5);
        for(int j=0;j<2;j++){
            int x=275+j*65,y=120-j*9;
            DM_F(x,y,x+12,y+107,3,1);
            DM_F(x+4,y+52,x+22,y+36,2,1);
            DM_F(x+22,y+36,x+30,y+83,2,1);
        }
        DM_F(280,173,345,164,2,1);DM_F(276,133,342,124,2,1);
        DM_L(296,155,359,146,1);DM_L(302,184,366,175,1);
        DM_L(282,167,346,159,1);
        for(int j=0;j<5;j++)DM_L(280+3*j,238,364,230-j*3,1);
        for(int j=0;j<5;j++){
            dm_pin(fb,450+j*18,113+j*9,5);
            DM_T(425+j*9,160+j*7,518+j*11,168+j*7,2,4,0);
        }
        for(int j=0;j<4;j++)dm_rail(fb,166+18*j,392+21*j,482+21*j,349+21*j,16);
        dm_rail(fb,39,444,215,330,13);
    }
    kas_dim_pool(fb,471,198,206,412,39);
    for(int j=0;j<27;j++){
        int x=dm_r(j,seed,730)+20,y=391+dm_r(seed,j,89);
        DM_P(DM_TIN,{x,y},{x+29,y-7},{x+15,y+2},{x-6,y+5});
        DM_L(x,y,x+29,y-7,0);
    }
    for(int j=0;j<8;j++)DM_L(60+j*4,300,56+j*4,479,0);
    if(stage==5){
        for(int j=0;j<5;j++)dm_rail(fb,54+j*57,472-j*18,327+j*62,387-j*16,17);
    }
}
static void dm_chair(uint8_t *fb,int stage,int seed){
    dm_lattice(fb,stage,seed);
    if(stage<6)return;
    DM_P(1,{238,375},{525,348},{474,479},{0,479},{0,436});
    dm_rail(fb,333,284,325,403,18);
    dm_rail(fb,514,296,529,425,20);
    dm_rail(fb,324,379,522,398,9);
    dm_rail(fb,448,431,523,382,11);
    dm_rail(fb,225,430,459,450,10);
    DM_P(1,{243,377},{452,398},{520,327},{520,299},{248,345});
    DM_P(DM_TIN,{243,350},{345,286},{523,300},{450,374});
    for(int i=0;i<8;i++)DM_F(249+i*13,349-i*8,451+9*i,372-i*9,3,1);
    DM_L(249,348,451,371,0);DM_L(451,373,524,298,0);
    DM_L(249,359,450,382,0);DM_L(451,381,524,308,0);
    for(int i=1;i<5;i++)dm_rail(fb,244+i*39,224+i*3,240+i*42,348+i*4,12);
    dm_rail(fb,237,338,454,357,20);
    dm_rail(fb,225,167,451,180,24);dm_rail(fb,225,259,450,273,14);
    dm_rail(fb,225,144,234,470,24);
    dm_rail(fb,452,161,465,483,26);
    dm_twine(fb,232,337,10,18);dm_twine(fb,461,357,11,19);
    dm_twine(fb,226,166,5,16);dm_twine(fb,454,180,6,18);
    dm_pin(fb,227,257,6);dm_pin(fb,457,274,6);
    DM_F(212,346,174,425,4,1);DM_F(212,345,174,425,2,0);
    DM_F(174,425,161,440,3,1);DM_F(174,425,161,440,1,0);
    /* Luggage ticket with a split pin. Draw the three letters in the
       orbital hand rather than stretching the panel typeface. */
    DM_P(1,{255,211},{271,195},{439,207},{435,286},{268,276},{255,256});
    DM_P(DM_CHIP,{244,207},{261,188},{428,198},{426,268},{257,257},{244,244});
    DM_L(265,194,421,204,1);DM_L(265,252,419,262,1);
    DM_L(422,205,420,261,1);DM_O(265,222,8,1);DM_O(265,222,5,0);
    DM_F(264,222,211,196,6,1);DM_F(263,221,211,196,2,0);
    dm_pin(fb,414,213,4);
    DM_T(289,201,304,222,5,4,1);DM_T(304,222,319,202,4,6,1);
    DM_T(304,222,302,245,5,4,1);DM_L(303,223,299,246,1);
    DM_E(342,225,17,23,1);DM_E(342,225,12,19,0);
    kas_ellipse(fb,343,224,11,18,1);
    DM_T(368,207,368,238,5,4,1);DM_A(382,235,14,126,266,5,1);
    DM_T(396,237,397,209,4,6,1);DM_L(399,235,398,214,1);
    DM_L(283,241,387,254,1);DM_L(284,243,381,255,1);
}
/* Pose at the boundary, drawn in profile against the bulkhead. */
static void dm_profile(uint8_t *fb,int seed){
    /* Neck, shadow, shoulder, temple, cheek and the far lip. */
    DM_P(DM_SLATE,{35,479},{69,355},{155,303},{161,218},{229,230},{217,293},{236,340},{314,392},{345,479});
    DM_P(1,{112,207},{228,229},{217,299},{163,256},{202,303},{97,337});
    DM_P(0,{94,92},{183,48},{217,57},{249,86},{261,113},{266,139},
      {262,158},{266,168},{290,192},{288,197},{275,201},{271,208},{280,216},
      {279,219},{273,221},{275,225},{274,228},{268,231},{266,235},
      {267,245},{264,252},{259,255},{248,255},{210,244},{160,209},{110,195});
    DM_P(DM_TIN,{248,87},{261,113},{264,135},{254,128},{227,124},{183,143},{179,184},{203,205},{221,224},{181,214},{138,202},{106,167},{130,89});
    DM_P(1,{144,166},{185,193},{222,235},{254,251},{257,254},{251,255},{207,245},{155,214},{133,185});
    DM_P(DM_TIN,{218,138},{245,141},{257,149},{264,167},{268,179},{249,161},{216,154});
    DM_P(1,{214,139},{230,130},{253,133},{260,141},{251,136},{234,135});
    DM_P(1,{225,148},{243,146},{259,150},{263,146},{259,153},{253,154},{254,161},{247,164},{245,159},{244,154});
    DM_O(250,154,2,0);DM_L(230,156,244,162,1);DM_L(238,161,245,164,1);
    DM_L(254,157,260,155,1);DM_L(246,146,256,144,1);
    DM_P(DM_TIN,{267,181},{286,193},{278,199},{264,199},{259,197});
    DM_P(1,{257,197},{266,195},{270,200},{280,198},{275,201},{270,201},{267,198});
    DM_P(1,{274,210},{280,216},{277,220},{261,216},{255,218},{264,214});
    DM_P(DM_SLATE,{260,217},{274,222},{274,227},{267,227});
    DM_L(261,228,268,229,1);DM_L(271,225,267,223,0);
    DM_P(DM_SLATE,{257,232},{264,230},{264,238},{261,237});
    DM_L(248,166,242,167,1);DM_O(234,180,1,1);
    /* Loose hair, interrupted highlights. */
    DM_O(93,138,104,1);DM_O(131,114,98,1);
    DM_P(1,{-2,381},{4,122},{72,23},{143,12},{202,19},{238,42},{245,68},
      {216,122},{204,154},{201,190},{174,176},{174,210},{181,257},{156,330},{164,368});
    for(int j=0;j<57;j++){
        int x=dm_r(j,seed,233)-15,y=dm_r(j,seed+1,44)+30;
        int s=x>171?1:-1;
        int c=x>175?1:j%4!=0;
        int t=dm_r(j,20,24)-10;
        int a=148+t/2,b=20+dm_r(j,seed+9,22);
        DM_T(a,b,(a+x)/2,b-2,1,2,c);
        DM_T((a+x)/2,b-2,x,y,2,3,c);
        int arm=x;
        for(int i=1;i<=6;i++){
            int z=arm+s*(i<3?21-i*4:-8)+kas_isin(26*i+j*4)/61;
            int u=y+32+dm_r(j,i,16);
            DM_T(x,y,z,u,i>=4?2:3,i>=4?1:2,c);
            if(i<4&&j%5==1)DM_T(x+4,y,z+4,u,2,1,c);
            x=z;y=u;
        }
    }
    /* Hair part sweeping down over the brow. */
    DM_P(1,{118,26},{170,10},{219,23},{248,45},{271,88},{268,122},{251,88},{214,73},{193,91},{155,154},{129,153});
    for(int j=0;j<13;j++){
        int a=197+2*j,b=49+j*2;
        int x=183+3*j,y=121+dm_r(j,seed,36);
        DM_T(a,b,x,y,7,5,1);DM_T(x,y,x+9,y+42,5,2,1);
        DM_T(x+9,y+42,x+14-dm_r(j,seed,38),y+88,2,1,1);
    }
    for(int j=0;j<13;j++){
        int x=174+j*2,y=13+j*4;
        DM_T(x,y,224+j,23+5*j,1,j%3?1:3,0);
        DM_T(224+j,23+j*5,245+j,46+j*5,j%3?1:3,1,0);
        DM_L(245+j,46+j*5,254+j,72+j*4,0);
    }
    DM_T(256,64,273,100,5,2,1);DM_T(273,100,265,129,2,1,1);
    DM_T(217,70,192,138,4,3,0);DM_T(192,138,200,192,3,1,0);
    DM_T(234,80,209,149,2,2,0);DM_T(209,149,222,184,2,1,0);
    /* Upturned coat collar. */
    DM_P(1,{-2,266},{52,282},{150,306},{210,344},{236,323},{259,356},{308,378},{346,416},{362,481},{-2,481});
    DM_P(DM_SLATE,{40,294},{106,296},{215,346},{236,391},{143,329});
    DM_P(DM_CHIP,{212,342},{235,317},{242,350},{265,358},{302,412},{246,369});
    DM_P(DM_NIGHT,{252,351},{306,376},{332,402},{359,460},{348,467},{304,404});
    DM_T(11,318,172,366,7,1,0);DM_T(172,366,267,452,3,1,0);
    DM_T(73,382,261,417,3,1,0);DM_T(73,390,154,404,3,1,DM_SLATE);
    DM_T(225,398,305,446,7,1,DM_SLATE);DM_T(231,398,312,444,2,1,0);
    DM_L(255,361,308,425,0);
    for(int j=0;j<13;j++){
        int x=105+j*5,y=29+(12-j)*3;
        DM_T(x,y,x-34,y+77,2,1,j%4?1:0);
        DM_T(x-34,y+77,x+9,y+142,1,2,j%4?1:0);
        DM_T(x+9,y+142,x+2,y+191,2,1,j%4?1:0);
    }
    dm_pin(fb,265,383,7);
}
static void dm_door(uint8_t *fb,int stage,int seed){
    kas_clear(fb,1);
    DM_B(0,0,799,479,DM_NIGHT);
    DM_P(DM_TIN,{-3,-3},{357,-3},{345,409},{-3,428});
    for(int j=0;j<204;j++){
        int x=dm_r(seed,j,800),y=dm_r(j,seed,311);
        DM_L(x,y,x,y+dm_r(x,j,89),dm_r(j,3,8)>0);
    }
    for(int i=0;i<6;i++){
        DM_A(74,298,225+10*i,0,89,5,1);
        DM_A(74,298,228+10*i,0,89,2,0);
        DM_L(302+10*i,298,302+10*i,452,0);
        DM_F(303+10*i,298,303+10*i,452,4,1);
    }
    /* The metal ribs recede behind her profile, leaving a clear strip
       of light all the way from brow to collar. */
    DM_P(DM_CHIP,{234,44},{318,109},{315,336},{298,356},{205,323},{151,157});
    DM_P(DM_TIN,{240,32},{324,77},{319,124},{310,129},{287,97});
    for(int i=0;i<80;i++){
        int x=dm_r(i,seed,120)+186,y=dm_r(i,1,240)+50;
        DM_L(x,y,x+dm_r(i,x,4),y+dm_r(i,y,11),1);
    }
    DM_B(0,408,799,479,DM_WOOD);
    for(int j=-5;j<=5;j++)DM_L(537+56*j,407,537+82*j,479,0);
    DM_B(350,415,780,429,1);DM_B(372,417,744,419,0);
    DM_B(318,431,790,447,1);DM_B(351,431,781,434,0);
    DM_B(302,452,799,479,1);DM_B(309,454,791,456,0);
    for(int i=0;i<150;i++){
        int x=dm_r(seed,i,802),y=dm_r(i,seed,55)+421;
        DM_L(x,y,x+dm_r(i,5,30),y,dm_r(i,y,4)!=0);
    }
    for(int j=0;j<3;j++){
        int x=773+12*j;
        DM_F(x,0,x,402,11,1);DM_F(x-2,0,x-2,402,2,0);
        for(int y=35;y<390;y+=68)dm_pin(fb,x,y,4);
    }
    /* Broad arched steel doorway with the drill holes still visible. */
    const int x=554,y=202;
    for(int j=0;j<8;j++){
        const int r[]={207,202,197,194,159,156,147,143};
        const int c[]={1,0,1,DM_SLATE,1,0,1,0};
        DM_O(x,y,r[j],c[j]);DM_B(x-r[j],y,x+r[j],410,c[j]);
    }
    for(int i=0;i<=20;i++){
        int a=i*128/20;
        int u=x+kas_icos(a)*176/1024,v=y-kas_isin(a)*176/1024;
        dm_pin(fb,u,v,6);
    }
    for(int j=0;j<4;j++){
        dm_pin(fb,x-176,244+48*j,7);dm_pin(fb,x+176,244+48*j,7);
    }
    int opening=stage==6?0:34-4*stage;
    DM_O(x,y,141,DM_WOOD);DM_B(413,y,695,408,DM_WOOD);
    for(int j=0;j<15;j++){
        int u=428+j*18;
        DM_L(u,202,u,405,0);DM_L(u+3,202,u+3,405,0);
    }
    for(int j=0;j<3;j++){
        int v=198+84*j;
        DM_B(415,v,693,v+26,1);DM_L(415,v+3,693,v+3,0);DM_L(415,v+23,693,v+23,0);
        for(int i=0;i<5;i++)dm_pin(fb,442+56*i,v+13,5);
    }
    if(opening){
        DM_B(x-opening,67,x+opening,415,0);
        DM_P(0,{x-opening,410},{x+opening,410},{654+opening,480},{284,480});
        for(int j=0;j<5;j++)DM_L(430-j*16,428+10*j,563+j*7,428+10*j,1);
    }
    DM_B(538-opening,70,553-opening,410,1);DM_L(540-opening,70,540-opening,411,0);
    DM_B(554+opening,70,570+opening,410,1);DM_L(567+opening,70,567+opening,411,0);
    DM_B(480,102,628,163,1);DM_R(483,105,625,160,0);DM_R(487,109,621,156,0);
    kas_text(fb,508,113,"EXIT",4,4,0,KAS_TEXT_STENCIL,seed);
    dm_pin(fb,497,133,4);dm_pin(fb,609,133,4);
    for(int j=0;j<2;j++){
        int u=504-opening+100*j+2*opening*j;
        DM_O(u,255,23,1);DM_C(u,255,21,0);DM_C(u,255,17,0);
        if(stage>=6){DM_O(u,255,8,0);DM_O(u,255,5,1);}
        else{DM_O(u,255,11,DM_SLATE);DM_T(u,255,u-53+j*106,255,6,12,0);}
    }
    if(stage==6){
        dm_rail(fb,444,189,677,374,24);
        dm_rail(fb,442,375,667,191,26);
        dm_pin(fb,446,190,6);dm_pin(fb,675,373,6);
        dm_pin(fb,443,374,6);dm_pin(fb,671,187,6);dm_pin(fb,556,282,6);
        dm_twine(fb,556,270,4,21);
    }
    kas_dim_pool(fb,497,220,172,423,37);
    dm_profile(fb,seed);
}
static void il_model(uint8_t *fb,int view,int stage,int seed){
    if(view==1)dm_chair(fb,stage,seed);
    else if(view==2)dm_door(fb,stage,seed);
    else dm_wide(fb,stage,seed);
}
#undef DM_P
#undef DM_L
#undef DM_B
#undef DM_R
#undef DM_F
#undef DM_T
#undef DM_O
#undef DM_C
#undef DM_E
#undef DM_A
