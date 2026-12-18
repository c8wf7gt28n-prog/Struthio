/* The key is drawn from Kas's study in the workshop book. Lamplight,
 * wear, pitch of the steel and the cut pattern stay fixed as she works.
 * Coordinates of the four specimen drawers are the browser hit targets.
 * All object locations and forms belong to the selected historical turn. */
enum {
    KI_P=KAS_PAT(KAS_PAT_CONCRETE,0),KI_M=KAS_PAT(KAS_PAT_GREY,29),
    KI_S=KAS_PAT(KAS_PAT_GREY,49),KI_H=KAS_PAT(KAS_PAT_SHADOW,1),
    KI_D=KAS_PAT_DARK,KI_W=KAS_PAPER
};
#define KI_L(...) kas_line(fb,__VA_ARGS__)
#define KI_T(...) kas_line_thick(fb,__VA_ARGS__)
#define KI_BX(...) kas_rect_fill(fb,__VA_ARGS__)
#define KI_R(...) kas_rect(fb,__VA_ARGS__)
#define KI_O(...) kas_disc(fb,__VA_ARGS__)
#define KI_C(...) kas_circle(fb,__VA_ARGS__)
#define KI_A(...) kas_arc(fb,__VA_ARGS__)
#define KI_E(...) kas_ellipse_fill(fb,__VA_ARGS__)
#define KI_SH(p,...) do{const kas_pt pts[]={__VA_ARGS__}; \
    kas_poly_fill(fb,pts,(int)(sizeof pts/sizeof *pts),p);}while(0)

static int ki_hash(int x,int y,int m){return (int)(kas_hash2(x,y)%(unsigned)m);}
static void ki_card(int x,int y,int u,int v,int cut,int p){
    KI_SH(p,{x+cut,y},{u-cut,y},{u,y+cut},{u,v-cut},{u-cut,v},{x+cut,v},{x,v-cut},{x,y+cut});
}
static void ki_title(int x,int y,const char *s,int scale,int ink){
    lettering(x-kas_text_width(s,-1,scale)/2,y,s,scale,ink);
}
static void ki_rivet(int x,int y,int r){
    int a=ki_hash(x,y,256),dx=kas_icos(a)*(r-2)/1024,dy=kas_isin(a)*(r-2)/1024;
    KI_O(x+1,y+2,r+3,1);KI_O(x,y,r+2,1);KI_O(x,y,r,KI_P);
    KI_A(x,y,r+2,17,124,1,0);KI_A(x,y,r-1,149,261,2,1);
    KI_L(x-dx,y-dy+1,x+dx,y+dy+1,0);KI_T(x-dx,y-dy,x+dx,y+dy,2,1);
}
static void ki_bench(int cut){
    kas_clear(fb,1);
    KI_SH(KI_S,{231,0},{651,0},{387,334},{0,334});
    KI_SH(KI_D,{650,0},{718,0},{496,334},{387,334});
    for(int j=0;j<1620;j++){
        int a=ki_hash(j,44,995)-198,y=ki_hash(j,6,335),n=ki_hash(j,94,150)+18;
        int lit=(a+y*4/5>192&&a+y*4/5<660);
        int c=ki_hash(j,15,100)>(lit?16:5);
        int last=y;
        for(int i=1;i<=5;i++){
            int x=a+n*i/5,rad=x-538;
            int yp=y+kas_isin(x+ki_hash(j,211,95))*2/1024+
               (y>262?1:-1)*12*61/(61+(y-262)*(y-262)+rad*rad/5);
            kas_line_taper(fb,a+n*(i-1)/5,last,x,yp,1+ki_hash(i,j,2),1,c);
            last=yp;
        }
    }
    for(int y=74;y<330;y+=98){
        KI_BX(0,y,799,y+4,1);
        for(int j=0;j<11;j++){
            int x=ki_hash(j,y,800);
            KI_L(x,y+5,x+ki_hash(j,y+1,85),y+5,0);
        }
        ki_rivet(236,y+12,6);ki_rivet(777,y+11,6);
    }
    kas_dim(fb,37);
    /* Maker's rule against the back edge. */
    KI_BX(202,0,799,22,1);KI_BX(202,0,799,14,KI_H);
    for(int x=205;x<800;x+=5)KI_L(x,0,x,x%50==0?14:x%25==0?10:6,1);
    KI_L(212,18,799,18,0);
    /* Brass swarf near the back of the vise. */
    if(cut)for(int j=0;j<39;j++){
        int x=436+ki_hash(j,339,290),y=215+ki_hash(j,12,76);
        int a=ki_hash(j,32,256);
        KI_A(x+2,y+2,ki_hash(j,137,8)+3,a,a+91,3,1);
        KI_A(x,y,ki_hash(j,137,8)+3,a,a+91,1,0);
    }
    KI_BX(214,0,218,333,1);KI_L(219,0,219,333,0);
}

/* Coordinates of the study run along the shaft. All the engraved lines and
 * teeth are laid out in this system, then rotated on to the black surface. */
static int ki_x(int u,int v){return 646+(989*u+265*v)/1024;}
static int ki_y(int u,int v){return 128+(989*v-265*u)/1024;}
static void ki_bar(int u,int v,int p,int q,int width,int color){
    KI_T(ki_x(u,v),ki_y(u,v),ki_x(p,q),ki_y(p,q),width,color);
}
static void ki_slab(int u,int v,int p,int q,int color){
    KI_SH(color,{ki_x(u,v),ki_y(u,v)},{ki_x(p,v),ki_y(p,v)},
        {ki_x(p,q),ki_y(p,q)},{ki_x(u,q),ki_y(u,q)});
}
static void ki_bow(int x,int y,int shadow){
    /* Three pierced lobes with a rolled rim and a solid watchful centre. */
    static const int px[3]={-38,-13,44},py[3]={-42,54,-14};
    for(int i=0;i<3;i++){
        int u=x+px[i],v=y+py[i];
        KI_O(u,v,54,1);
        if(shadow)continue;
        KI_O(u,v,51,KI_H);KI_A(u,v,49,147,313,7,1);KI_A(u,v,51,144,224,1,0);
        KI_A(u,v,48,41,91,3,0);KI_C(u,v,44,1);
        KI_O(u,v,39,1);KI_A(u,v,40,32,127,4,1);
        KI_A(u,v,36,154,251,2,0);KI_O(u,v,33,KI_D);
        /* A little iridescent engraving inside each lobe. */
        int dx=px[i],dy=py[i];
        int bx=u+dx*13/55,by=v+dy*13/55;
        KI_O(bx,by,16,1);KI_O(bx,by,14,KI_M);KI_O(bx,by,11,1);
        KI_O(bx,by,7,KI_H);KI_O(bx-3,by-2,5,1);KI_O(bx-4,by-4,2,0);
        for(int side=-1;side<=1;side+=2){
            int tx=u-dy*side*20/55-dx*6/55;
            int ty=v+dx*side*20/55-dy*6/55;
            KI_O(tx,ty,10,1);KI_O(tx,ty,8,KI_P);KI_O(tx,ty,6,1);
            ki_rivet(tx,ty,4);
            kas_line_taper(fb,x,y,tx,ty,11,4,KI_M);
            KI_L(x,y,tx,ty,0);
        }
        for(int j=0;j<24;j++){
            int a=j*256/24;
            int dx=kas_icos(a)*43/1024,dy=kas_isin(a)*43/1024;
            KI_O(u+dx,v+dy,3,1);KI_O(u+dx-1,v+dy-1,2,j%3?KI_M:0);
        }
    }
    KI_O(x,y,46,1);
    if(shadow)return;
    KI_O(x,y,43,KI_M);KI_C(x,y,40,1);KI_C(x,y,38,0);KI_O(x,y,36,1);
    for(int i=0;i<40;i++){
        int a=i*256/40,dx=kas_icos(a),dy=kas_isin(a),l=i%5?31:35;
        KI_L(x+dx*21/1024,y+dy*21/1024,x+dx*l/1024,y+dy*l/1024,0);
    }
    KI_SH(1,{x-34,y},{x,y-22},{x+34,y},{x,y+22});
    for(int j=-30;j<=30;j++){
        int w=16*(900-j*j)/900;
        KI_L(x+j,y-w,x+j,y+w,0);
    }
    KI_O(x,y,15,1);KI_C(x,y,12,0);KI_O(x-5,y-6,4,0);KI_O(x+4,y+4,1,0);
}
static void ki_collar(int u,int w,int radius){
    ki_slab(u-2,-radius-2,u+w+3,radius+2,1);
    ki_slab(u,-radius,u+w,radius,KI_M);
    ki_slab(u,-radius+4,u+w,-radius+9,0);
    ki_slab(u,-2,u+w,8,1);
    ki_bar(u,13,u+w,13,2,0);
    ki_bar(u+1,-radius+2,u+1,radius-2,1,0);
}
static int ki_height(int t){
    static const int cut[]={78,78,78,42,42,76,76,76,60,60,44,44,44,44,44,78,78,78,78,40,40,69,69,69,69};
    return cut[t/5];
}
static void ki_brass(int form){
    int smoked=form==1||form==2;
    int x=ki_x(0,0),y=ki_y(0,0);
    ki_bar(-395,12,0,12,48,1);ki_bow(x+6,y+14,1);
    /* The soot and the traced outline occupy the same face as the cuts. */
    for(int t=0;t<125;t++){
        int h=form>=3?ki_height(t):78;
        int u=t-378;
        ki_bar(u,6,u,h+10,5,1);
        if(t>2&&h==78)ki_bar(u,h+5,u,h+7,2,t%3?1:0);
    }
    for(int t=0;t<125;t++){
        int u=t-378,h=form>=3?ki_height(t):78;
        int p=smoked?KI_D:((t+2)%46<7||t>90?KI_H:KI_P);
        ki_slab(u,12,u+1,h,p);
        if(!smoked&&t%17==1)ki_bar(u,31,u,35+ki_hash(t,45,h-35),1,1);
        if((h>63&&t%7==5)||t==0)ki_bar(u,23,u,32+ki_hash(t,26,h-32),1,1);
        if(form==2||form>=3){
            int b=ki_height(t);
            ki_bar(u,b-2,u+1,b-2,2,form==2?0:1);
            if(t>0&&b!=ki_height(t-1))ki_bar(u,b-1,u,ki_height(t-1)-2,3,form==2?0:1);
        }
    }
    ki_bar(-378,14,-378,78,2,0);ki_bar(-254,14,-254,78,2,1);
    if(form==2){
        ki_bar(-377,74,-255,74,1,1);
        for(int t=5;t<123;t+=14)ki_bar(t-378,67,t-378,73,1,0);
    }
    /* The two straight witness lines survive the cut. */
    ki_bar(-375,28,-257,28,2,smoked?0:1);
    for(int j=0;j<4;j++){
        int u=-357+j*28;
        ki_bar(u-3,34,u+3,34,1,smoked?0:1);
        ki_bar(u,31,u,37,1,smoked?0:1);
    }
    ki_bar(-404,0,-58,0,43,1);
    ki_slab(-406,-17,-61,17,KI_M);
    ki_slab(-406,-13,-61,-7,0);ki_slab(-406,0,-61,9,1);
    ki_bar(-402,13,-67,13,2,0);ki_bar(-405,-19,-75,-19,1,0);
    for(int i=0;i<270;i++){
        int u=ki_hash(i,22,294)-388,v=ki_hash(i,33,36)-18;
        if(v<-6&&v> -13)continue;
        ki_bar(u,v,u+1+ki_hash(i,11,10),v,1,v>=0&&v<12?0:1);
    }
    int band[]={-402,-391,-240,-228,-211,-146,-131,-98,-82};
    for(int i=0;i<9;i++)ki_collar(band[i],i%3==1?11:6,i%3==1?28:23);
    /* Narrow turns of knurling on the two grip rings. */
    for(int j=0;j<10;j++){
        ki_bar(-202+5*j,0,-198+5*j,7,2,0);
        ki_bar(-202+5*j,7,-198+5*j,0,1,0);
    }
    ki_bow(x,y,0);
    /* Sharpen the highlight on the leading edge. */
    int u=ki_x(-145,-18),v=ki_y(-145,-18);
    KI_L(u-15,v+4,u+15,v-4,0);KI_L(u-4,v-15,u+4,v+15,0);KI_O(u,v,3,0);
}
static void ki_wheel(int x,int y,int r,int a,int n){
    KI_O(x+3,y+5,r+3,1);KI_O(x,y,r+2,1);KI_O(x,y,r,KI_H);
    KI_A(x,y,r-2,146,280,4,1);KI_A(x,y,r-2,31,131,3,0);
    KI_C(x,y,r-5,1);KI_C(x,y,r-10,1);
    for(int j=0;j<n;j++){
        int angle=a+j*256/n,dx=kas_icos(angle)*(r*3/5)/1024,dy=kas_isin(angle)*(r*3/5)/1024;
        int p=x+dx,q=y+dy;
        KI_O(p,q,r/4,1);KI_A(p,q,r/4,144,237,2,0);KI_A(p,q,r/4-3,41,113,1,0);
    }
    KI_O(x,y,r/4+3,1);ki_rivet(x,y,r/4);
}
static void ki_latch(int stamped,int fitted){
    /* The same steps are impressed in the wax and filed into the bit. */
    for(int i=0;i<5;i++){
        int y=81+i*44;
        KI_T(11,y,65,y,19,1);KI_T(11,y-4,65,y-4,5,KI_W);
        ki_card(16,y-16,43,y+15,5,1);ki_card(18,y-14,41,y+13,5,KI_S);
        KI_BX(20,y-12,39,y-8,0);KI_R(20,y+6,39,y+11,1);
    }
    ki_card(44,52,181,302,17,1);ki_card(47,56,177,295,18,KI_H);
    ki_card(51,59,173,292,15,1);ki_card(54,62,170,289,15,KI_S);
    for(int i=0;i<4;i++)ki_rivet(70+i%2*83,79+i/2*192,8);
    int x=113,y=165;
    KI_O(x+4,y+5,80,1);KI_O(x,y,79,1);KI_O(x,y,76,KI_P);
    KI_A(x,y,73,146,261,5,1);
    KI_C(x,y,69,1);KI_O(x,y,64,1);KI_C(x,y,61,0);
    for(int i=0;i<64;i++){
        int a=i*4,u=kas_icos(a),v=kas_isin(a);
        KI_L(x+u*66/1024,y+v*66/1024,x+u*(i%4?69:73)/1024,y+v*(i%4?69:73)/1024,1);
    }
    KI_O(x,y,54,KI_H);KI_C(x+1,y+1,51,1);KI_C(x,y,48,1);
    if(fitted){
        KI_O(x,y,44,1);KI_C(x,y,39,0);KI_O(x,y,30,KI_P);
        KI_O(x,y,24,1);KI_O(x-8,y-6,6,0);
        KI_T(x+35,y,x+69,y,5,0);ki_rivet(x+68,y,7);
        ki_card(70,225,155,259,8,0);ki_card(73,228,152,256,6,1);
        ki_title(113,232,"ROUTE",2,0);
        return;
    }
    KI_SH(1,{x-5,y},{x+5,y},{x+13,y+40},{x-13,y+40});
    KI_O(x,y-16,18,1);KI_A(x+1,y-15,18,145,248,2,0);
    KI_L(x-8,y+40,x+13,y+40,0);KI_L(x+14,y+40,x+10,y+25,0);
    KI_BX(65,242,161,260,1);
    for(int j=0;j<25;j++)KI_BX(73+j*3,257-ki_height(j*5)/7,74+j*3,257,stamped?0:KI_M);
    if(stamped)for(int j=0;j<18;j++){
        int a=ki_hash(j,4,150),l=54+ki_hash(j,3,6);
        KI_O(x+kas_icos(a)*l/1024,y-kas_isin(a)*l/1024,ki_hash(j,21,2)+1,0);
    }
}
static void ki_kitchen(int hot){
    /* A low burner, stove, tin pot and plume of steam. */
    KI_BX(14,66,200,227,KAS_PAT(KAS_PAT_TILE,31));
    KI_SH(KI_S,{10,71},{191,71},{24,226},{10,226});
    KI_BX(14,66,30,227,1);KI_BX(178,66,200,227,1);
    for(int j=0;j<3;j++){
        int t=hot?58:23;
        for(int k=0;k<t;k++){
            int x=77+j*19+kas_isin(k*6+j*14)*8/1024;
            kas_line_taper(fb,x,131-k,x+kas_icos(k*6+j*14)/400,129-k,5-k*4/t,3,KI_H);
        }
    }
    KI_O(108,279,60,1);ki_card(12,233,202,308,7,1);ki_card(17,237,197,303,6,KI_S);
    KI_BX(22,256,192,297,1);ki_rivet(47,275,14);ki_rivet(167,275,14);
    for(int j=0;j<8;j++)KI_BX(74+j*9,263,77+j*9,287,j>=5&&hot?0:KI_M);
    KI_E(108,233,91,17,1);KI_E(108,231,86,12,KI_M);
    KI_E(108,228,78,11,1);
    for(int j=0;j<11;j++){
        int x=47+j*12;
        kas_line_taper(fb,x,226+kas_isin(j*12)*5/1024,x+(j-5),hot?197+ki_hash(j,60,19):214,9,1,0);
    }
    KI_A(108,159,60,0,129,15,1);KI_A(108,159,60,5,118,3,0);
    KI_A(108,159,65,34,96,4,1);
    KI_SH(1,{55,177},{27,148},{11,152},{17,162},{38,202},{68,209});
    KI_T(24,158,48,184,5,0);
    KI_SH(1,{64,147},{152,147},{174,186},{171,212},{43,212},{40,186});
    KI_SH(KI_M,{66,147},{147,147},{170,189},{166,202},{47,202},{45,189});
    KI_SH(0,{76,150},{92,148},{80,192},{58,192});
    KI_E(107,207,63,12,1);KI_E(106,204,61,8,KI_D);
    KI_T(46,195,165,195,6,1);KI_T(47,198,165,198,2,0);
    KI_E(108,148,53,12,1);KI_E(106,145,51,10,KI_H);KI_E(108,143,39,5,1);
    KI_O(108,131,11,1);KI_O(105,128,5,0);
}
static void ki_projector(int lit){
    for(int j=0;j<7;j++){
        int k=j*13,l=80+j*19;
        KI_T(43+k,274,39+k,119,2,0);
        KI_T(183,l,207,l-18,2,1);
    }
    ki_card(24,152,148,257,7,1);ki_card(28,156,144,253,6,KI_H);
    KI_BX(35,160,137,248,1);
    KI_R(43,170,91,238,0);KI_R(47,174,87,234,0);
    for(int j=0;j<6;j++)KI_BX(51,180+j*8,82,181+j*8,0);
    KI_T(47,111,109,173,10,1);KI_T(150,111,88,173,10,1);
    KI_T(47,111,109,173,3,0);KI_T(150,111,88,173,3,0);
    ki_wheel(56,101,45,7,6);ki_wheel(153,100,44,39,6);
    if(lit)KI_SH(0,{174,181},{212,156},{212,245},{174,216});
    KI_BX(138,180,181,213,1);KI_BX(142,186,180,191,0);KI_BX(141,202,181,208,KI_M);
    for(int j=0;j<3;j++)KI_BX(147+j*11,175,152+j*11,216,1);
    KI_E(183,197,10,26,1);KI_E(185,197,7,22,KI_M);KI_E(186,195,4,17,lit?0:1);
    KI_R(100,171,130,234,0);
    for(int j=0;j<4;j++){
        KI_BX(104,175+j*14,125,185+j*14,KI_S);
        KI_BX(107,175+j*14,121,185+j*14,1);
    }
    KI_T(72,259,41,309,14,1);KI_T(72,259,41,309,2,0);
    KI_T(94,259,123,309,14,1);KI_T(94,259,123,309,2,0);
    KI_BX(27,253,146,267,1);KI_BX(28,256,145,260,KI_P);
    ki_rivet(112,245,8);
}
static void ki_vice(int cut){
    KI_BX(16,61,200,310,KI_D);
    for(int i=0;i<9;i++){
        int x=30+i*19;
        KI_BX(x,61,x+9,136-i*8,KI_M);
        KI_BX(x+2,61,x+4,136-i*8,0);
    }
    /* Two clamping jaws and a transverse lead screw. */
    KI_SH(KI_H,{41,185},{92,185},{110,220},{185,220},{148,250},{96,250});
    KI_BX(91,244,150,283,KI_M);KI_BX(61,282,173,293,0);
    KI_R(59,296,175,303,0);KI_BX(65,290,169,293,1);
    ki_rivet(75,281,7);ki_rivet(158,281,7);
    KI_SH(KI_S,{40,198},{53,150},{92,150},{92,203},{40,220});
    KI_SH(KI_M,{107,140},{150,140},{187,182},{187,216},{107,216});
    KI_BX(45,140,92,160,1);KI_BX(106,140,154,160,1);
    for(int j=0;j<2;j++){
        int x=44+62*j;
        KI_BX(x,133,x+48,151,KI_H);KI_BX(x,133,x+48,136,0);
        KI_R(x+2,138,x+46,149,1);ki_rivet(x+9,144,4);ki_rivet(x+39,144,4);
    }
    KI_BX(95,100,103,141,0);KI_L(98,101,98,139,1);
    KI_T(38,210,182,210,34,1);KI_T(38,205,182,205,15,KI_W);
    KI_T(38,210,182,210,8,1);KI_T(38,219,182,219,3,0);
    for(int j=0;j<23;j++)KI_T(50+j*5,200,46+j*5,219,2,1);
    KI_T(20,168,52,269,14,1);KI_T(19,165,51,266,5,0);
    ki_rivet(19,165,9);ki_rivet(51,266,9);ki_rivet(33,207,15);
    if(cut)for(int i=0;i<15;i++){
        int x=ki_hash(i,38,165)+27,y=267+ki_hash(i,68,45);
        KI_A(x,y,4,12,133,2,0);
    }
}
static void ki_lift(void){
    KI_BX(20,64,194,317,1);KI_R(23,67,191,315,0);
    KI_BX(28,71,186,309,KI_S);KI_BX(41,107,173,299,1);
    KI_BX(47,111,167,297,KI_H);
    KI_SH(KI_M,{47,111},{167,111},{130,140},{84,140});
    KI_SH(KI_S,{47,111},{84,140},{84,234},{47,297});
    KI_SH(1,{167,111},{130,140},{130,234},{167,297});
    KI_SH(0,{47,297},{85,234},{129,234},{167,297});
    for(int j=0;j<4;j++){
        KI_L(87+j*12,235,60+j*32,297,1);
        KI_L(84-9*j,234+15*j,130+9*j,234+15*j,1);
    }
    KI_BX(86,142,128,233,0);KI_L(107,142,107,233,1);KI_O(107,170,8,1);
    KI_T(107,179,107,210,5,1);KI_T(103,206,98,228,3,1);KI_T(111,206,117,228,3,1);
    KI_SH(1,{100,178},{114,178},{119,212},{95,212});
    KI_SH(1,{101,173},{113,173},{118,185},{97,185});
    for(int side=0;side<2;side++)for(int j=0;j<2;j++){
        int start=48+side*92+j*14;
        for(int k=0;k<5;k++){
            int t=113+k*36;
            KI_T(start,t,start+12,t+36,6,1);KI_T(start,t+36,start+12,t,6,1);
            KI_L(start,t,start+12,t+36,0);KI_L(start,t+36,start+12,t,0);
            KI_O(start+6,t+18,2,0);
        }
    }
    KI_BX(67,76,148,103,1);
    for(int i=0;i<4;i++){KI_O(78+i*19,89,7,0);if(i<3)KI_O(78+i*19,89,5,1);}
    for(int i=0;i<2;i++)ki_rivet(36+i*142,91,7);
}
static void ki_wax(int x,int y,int wax){
    if(!wax){
        ki_card(x-58,y-19,x+58,y+23,5,KI_M);
        ki_card(x-58,y-25,x+56,y+13,6,KI_P);
        KI_BX(x-17,y-24,x+16,y+23,1);
        KI_L(x-14,y-22,x-14,y+21,0);KI_L(x+13,y-22,x+13,y+21,0);
        KI_O(x,y-4,9,KI_P);KI_O(x+2,y-7,8,1);
        for(int j=0;j<6;j++)KI_L(x-50+j*9,y+14,x-52+j*9,y+20,1);
    }else{
        KI_E(x,y+5,60,18,KI_M);
        for(int j=0;j<18;j++){
            int a=ki_hash(j,73,112)-56,b=ki_hash(j,171,25)-12;
            KI_E(x+a,y+b,12,8,KI_P);
        }
        KI_E(x,y,57,19,KI_P);
        if(wax==1){
            KI_E(x-8,y+2,34,9,KI_M);KI_E(x-7,y+1,34,7,KI_P);
            for(int j=0;j<5;j++)KI_E(x-29+j*12,y+ki_hash(j,2,9)-4,3,1,1);
        }else{
            for(int j=0;j<25;j++){
                int u=x-37+3*j;
                KI_BX(u,y-12,u+2,y-12+ki_height(j*5)/3,1);
            }
            KI_L(x-37,y-10,x+37,y-10,0);
        }
    }
}
static void ki_sample(int x,int y,int form){
    KI_T(x-75,y-6,x+33,y-6,9,0);KI_L(x-74,y-5,x+31,y-5,1);
    for(int j=0;j<25;j++){
        int a=x-67+2*j;
        KI_BX(a,y-2,a+1,y-2+(form<3?24:ki_height(j*5)/3),form==1?KI_S:0);
        if(form==2)KI_BX(a,y-4+ki_height(j*5)/3,a+1,y-1+ki_height(j*5)/3,1);
    }
    KI_BX(x-7,y-16,x,y+3,KI_H);KI_BX(x+11,y-14,x+16,y+2,0);
    for(int j=0;j<3;j++){
        int u=x+(j==2?56:34),v=y+(j==0?-12:j==1?12:0);
        KI_O(u,v,15,0);KI_O(u,v,10,1);
    }
    KI_O(x+41,y,10,0);KI_O(x+41,y,5,1);KI_O(x+39,y-2,2,0);
}
static void ki_file(int x,int y){
    KI_SH(KI_P,{x-75,y+4},{x+20,y-19},{x+26,y-1},{x-70,y+17});
    for(int i=0;i<23;i++){
        KI_L(x-74+i*4,y+5-i,x-65+i*4,y+15-i,1);
        KI_L(x-71+i*4,y+5-i,x-72+i*4,y+14-i,1);
    }
    KI_T(x+23,y-9,x+70,y-18,20,0);KI_T(x+27,y-6,x+69,y-15,8,1);
    KI_T(x+26,y-20,x+30,y,4,1);KI_T(x+20,y-18,x+24,y+2,5,KI_W);
    KI_O(x+71,y-18,4,0);
}
static void ki_glass(int x,int y){
    KI_SH(KI_M,{x-60,y-10},{x+11,y-26},{x+63,y+5},{x-13,y+24});
    KI_SH(1,{x-51,y-9},{x+10,y-21},{x+54,y+5},{x-12,y+19});
    KI_SH(KI_S,{x-36,y-8},{x+10,y-17},{x+45,y+4},{x-10,y+15});
    KI_SH(0,{x-28,y-16},{x-8,y-21},{x+4,y+17},{x-15,y+22});
    KI_T(x,y-21,x+13,y+15,3,0);
    KI_L(x-60,y-10,x+11,y-26,0);KI_L(x-60,y-10,x-14,y+21,0);KI_L(x-13,y+21,x+61,y+3,0);
    KI_L(x+8,y-15,x+26,y-19,0);KI_L(x+15,y-26,x+19,y-9,0);
}
static void ki_drawer(int station,int j,int wax,int brass){
    static const char *const waxes[]={"Hard wax","Soft wax","Impression"};
    static const char *const blanks[]={"Brass blank","Smoked brass","Traced brass","Cut key","Fitted key"};
    static const char *const names[]={"Warm Wall","Kitchen","Theater","Service Hatch","Tool roll"};
    const char *s=j==0?waxes[wax]:j==1?blanks[brass]:j==2?"File":"Blue glass";
    int place=readout(342,j),x=106+j*196;
    int here=place==station&&station<4;
    ki_card(x-94,344,x+94,471,7,here?0:KI_M);
    ki_card(x-92,346,x+92,469,7,1);
    if(here)ki_card(x-88,349,x+88,373,3,0);
    else KI_L(x-87,374,x+87,374,0);
    ki_title(x,352,s,2,here);
    if(j==0)ki_wax(x,405,wax);
    else if(j==1)ki_sample(x,406,brass);
    else if(j==2)ki_file(x,411);
    else ki_glass(x,406);
    int carried=place==4;
    if(carried)ki_card(x-88,440,x+88,464,4,0);
    else kas_line_dash(fb,x-87,438,x+87,438,4,3,0);
    ki_title(x,443,(unsigned)place<5?names[place]:"-",2,carried);
}
static void key_ink(int station){
    static const char *const title[]={"WARM WALL","KITCHEN","THEATER","SERVICE HATCH","LODGINGS"};
    static const char *const finish[]={
        "Clean / Hard wax","Clean / Soft wax","Clean / Impression",
        "Soot / Hard wax","Soot / Soft wax","Soot / Impression",
        "Scribed line","Fresh cut","Express lift"
    };
    int stage=readout(341,0);
    if((unsigned)station>=5||(unsigned)stage>=9){kas_clear(fb,1);return;}
    int wax=stage>=6?2:stage%3;
    int brass=stage>=6?stage-4:stage>=3;
    ki_bench(brass>=3);
    if(!station)ki_latch(wax==2,stage==8);
    if(station==1)ki_kitchen(wax==1);
    if(station==2)ki_projector(brass>=2);
    if(station==3)ki_vice(brass>=3);
    if(station==4)ki_lift();
    ki_card(7,9,207,44,7,0);ki_card(10,12,204,41,6,1);
    ki_title(107,17,title[station],2,0);
    ki_card(242,37,497,96,7,1);ki_card(245,40,494,93,7,0);ki_card(248,43,491,90,6,1);
    ki_title(370,52,"HOUSE KEY",3,0);
    KI_L(279,82,461,82,0);ki_rivet(259,65,5);ki_rivet(480,65,5);
    ki_brass(brass);
    ki_card(467,266,763,314,7,1);
    KI_L(483,276,746,276,0);KI_L(483,305,746,305,0);
    ki_title(615,281,finish[stage],2,0);
    KI_BX(0,329,799,479,1);KI_BX(0,332,799,335,KI_H);
    for(int j=0;j<4;j++)ki_drawer(station,j,wax,brass);
}
#undef KI_L
#undef KI_T
#undef KI_BX
#undef KI_R
#undef KI_O
#undef KI_C
#undef KI_A
#undef KI_E
#undef KI_SH
