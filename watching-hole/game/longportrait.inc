/* The Long Years. The same light well seen from two chairs. Originals:
 * 24 (sorting), 41 (tea), 184 (the drowned city). The clothespins,
 * contact prints, weather, woodcut cat and ironwork are drawn at print
 * time, so a changed address or a mark actually changes the picture. */
#define YP(c,...) do{const kas_pt pts_[]={__VA_ARGS__};kas_poly_fill(fb,pts_,(int)(sizeof pts_/sizeof *pts_),(c));}while(0)
#define YL(...) kas_line(fb,__VA_ARGS__)
#define YT(...) kas_line_taper(fb,__VA_ARGS__)
#define YD(...) kas_disc(fb,__VA_ARGS__)
#define YE(...) kas_ellipse_fill(fb,__VA_ARGS__)
#define YR(...) kas_rect_fill(fb,__VA_ARGS__)
#define YC(...) kas_circle(fb,__VA_ARGS__)
#define YA(...) kas_arc(fb,__VA_ARGS__)
static int yl_noise(int n,int key,int range){return (int)(kas_hash2(n,key)%(unsigned)range);}

/* Print in local paper coordinates. A small slant along each axis gives
 * the table a vanishing point. Leave the bottom margin for the date. */
static void yl_print(uint8_t *fb,int x,int y,int w,int h,int u,int v,int frame,int mark){
    const uint8_t *src=plates_buf()+frame*KAS_FB_BYTES;
    for(int j=-3;j<=h+4;j++)for(int i=-3;i<=w+4;i++){
        int a=x+i+u*j/h,b=y+j+v*i/w;
        int c=i<0||i>=w||j<0||j>=h;
        if(i>=4&&i<w-4&&j>=4&&j<h-9)
            c=kas_px_get(src,24+748*(i-4)/(w-8),16+448*(j-4)/(h-13));
        else if(j==h-1)c=1;
        kas_px(fb,a,b,c);kas_px(fb,a+1,b,c);
    }
    for(int i=0;i<14;i++){
        int a=yl_noise(i,frame,21)+7;
        int b=y+h-5+v*a/w;
        YL(x+u+a,b+1,x+u+a+2,b-yl_noise(i,mark,3),1);
    }
    if(mark){int a=x+u+w-9,b=y+v+h-6;YC(a,b,3,1);YD(a,b,1,1);}
}

static void yl_weather(uint8_t *fb,int x,int season,int day){
    int width=800-x;
    if(season==0){
        for(int i=0;i<135;i++){
            int a=x+yl_noise(i,day+7,width),b=yl_noise(i,day,292),h=6+yl_noise(i,17,25);
            YL(a,b,a-h/5,b+h,0);
            if(i%4==0){YE(a,b+h,2,4,1);YE(a-1,b+h-1,1,2,0);}
        }
    }else if(season==1){
        for(int i=0;i<55;i++){
            int a=x+yl_noise(i,day,width),b=yl_noise(i,15,266);
            YL(a,b,a-32,b+42,0);
        }
        for(int i=0;i<8;i++){
            int a=x+38+yl_noise(i,day+9,width-84),b=69+yl_noise(i,day,77),s=4+yl_noise(i,15,14);
            YT(a,b,a-s/2,b-s/2,3,2,1);YT(a-s/2,b-s/2,a-s,b-s/3,2,1,1);
            YT(a,b,a+s/2,b-s*2/3,3,2,1);YT(a+s/2,b-s*2/3,a+s,b-s/2,2,1,1);
        }
    }else if(season==2){
        for(int i=0;i<17;i++){
            int a=x+yl_noise(i,day+2,width),b=yl_noise(i,day,270);
            int r=yl_noise(i,9,16)+3,k=(i&1)?1:-1;
            YP(1,{a-r,b},{a-r/2,b-k*3},{a+r/3,b-k*4},{a+r,b-k*8},{a+r/2,b},{a,b+k*3});
            YL(a-r,b,a+r/2,b-k*3,0);YL(a-r-3,b+k*4,a-r/2,b-1,1);
        }
    }else{
        for(int i=0;i<310;i++){
            int a=x+yl_noise(i,day+8,width),b=yl_noise(i,day,295),r=1+yl_noise(i,3,3);
            if(i%9==0){YL(a-5,b,a+5,b,0);YL(a,b-5,a,b+5,0);}
            YD(a,b,r,0);
        }
    }
}
/* Relief in the lightest pane. A fruiting shoot outside the glass, a
 * swallow returning over the water, the last samaras, frost laid over
 * the putty. The long city negative stays in register through all four. */
static void yl_pane(uint8_t *fb,int season,int day){
    int p=yl_noise(day,28,17);
    if(season==1){
        int x=735+p,y=142+p;
        YP(0,{x-41,y+3},{x-25,y-11},{x-23,y-23},{x-32,y-44},{x+2,y-26},
             {x+11,y-10},{x+50,y-6},{x+27,y+11},{x+31,y+46},{x+10,y+23});
        YP(1,{x-40,y+2},{x-30,y-6},{x-19,y-9},{x-24,y-24},{x-30,y-40},
             {x-12,y-30},{x-1,y-22},{x+5,y-9},{x+48,y-6},{x+19,y},
             {x+48,y+12},{x+12,y+7},{x+23,y+18},{x+29,y+43},{x+7,y+22},
             {x-17,y+8},{x-28,y+4});
        YD(x-25,y-2,1,0);YT(x-25,y+2,x+3,y+5,5,1,0);
        for(int i=0;i<4;i++){
            YL(x-15+i*3,y-23+i*4,x-24+i*4,y-35+i*3,0);
            YL(x+8+i*3,y+14,x+23+i,y+36-i*4,0);
        }
    }else if(season<3){
        YT(805,93,759,152,8,4,1);YT(759,152,707,184,4,1,1);
        YT(764,146,742,104,3,1,1);YT(781,125,791,189,4,1,1);
        YL(800,107,761,153,0);YL(778,125,789,185,0);
        for(int i=0;i<11;i++){
            int a=725+yl_noise(i,12,77),b=135+(765-a)/2+yl_noise(i,9,30);
            YT(a,b,760,151,1,2,1);
            if(season==0){
                for(int j=0;j<5;j++){
                    int t=51*j+i*4,c=a+(kas_icos(t)*6)/1024,d=b+(kas_isin(t)*6)/1024;
                    YD(c,d,6,1);YD(c,d,4,0);
                }
                YD(a,b,5,0);YD(a,b,3,1);YD(a,b,1,0);
            }else{
                int h=yl_noise(i,day,12);
                YP(1,{a,b},{a+3,b+12},{a-2,b+24},{a-12,b+29+h},{a-10,b+11});
                YL(a,b+1,a-9,b+22+h,0);
            }
        }
    }else{
        for(int i=0;i<72;i++){
            int a=703+yl_noise(i,15,104),h=5+yl_noise(i,day,53);
            YT(a,299,a-h/2,299-h,10,1,0);
            for(int j=0;j<h;j+=8){
                YL(a-j/2,299-j,a-j/2-13,293-j,0);
                YL(a-j/2,299-j,a-j/2+4,287-j,0);
            }
        }
    }
}
static int yl_wire(int a,int x){
    int d=a-(x+800)/2;
    return 30-d*d/820;
}
static void yl_room(uint8_t *fb,int view,int season,int day,int seed,int mask){
    int x=view?532:435;
    const uint8_t *city=plates_buf()+184*KAS_FB_BYTES;
    /* The women in the complete panorama are below the sill. */
    kas_clear(fb,1);
    for(int j=0;j<309;j++)for(int i=x;i<800;i++){
        int sx=798-(i-x)*4/5,sy=j*7/8;
        kas_px(fb,i,j,kas_px_get(city,sx,sy));
    }
    yl_weather(fb,x,season,day);
    for(int i=0;i<(view?2:3);i++){
        int a=x+i*155;
        YR(a-9,0,a+8,310,1);YL(a+6,0,a+6,305,0);YL(a-6,0,a-6,308,0);
        YL(a+12,0,a+12,309,1);YL(a-13,0,a-13,308,1);
        for(int j=0;j<309;j+=11){
            YL(a-5,j,a-2,j-4,0);
            if(j%66==0){YD(a,j,6,1);YC(a,j,4,0);YL(a-1,j,a+1,j-2,0);}
        }
        for(int s=-1;s<=1;s+=2){
            YT(a,s+89,a+s*36,36,18,4,1);YT(a+s*36,36,a+s*77,8,4,1,1);
            YT(a+s*7,103,a+s*34,39,4,1,1);
            YL(a+s*6,84,a+s*32,39,0);
            YA(a+s*24,91,15,0,256,3,1);YC(a+s*24,91,11,1);
            YT(a+s*25,108,a+s*15,131,4,1,1);
        }
    }
    yl_pane(fb,season,day);
    YR(x,300,799,306,1);YL(x,301,799,301,0);
    for(int i=0;i<180;i++){
        int a=x-29+yl_noise(i,seed+18,879-x),b=311+yl_noise(i,day,170);
        YL(a,b,a+yl_noise(i,43,90),b-yl_noise(i,8,4),0);
    }
    /* Up to four marked cards leave an echo on the drying line. */
    static const int negatives[]={38,54,74,201,93,147,203,141,171,184,204,213,216,262,268,326};
    for(int a=x-39;a<804;a++){
        int b=yl_wire(a,x);
        YL(a,b-2,a,b+2,1);if(a%5)kas_px(fb,a,b,0);
    }
    int pin=0;
    for(int i=15;i>=0&&pin<(view?3:4);--i)if(mask&(1<<i)){
        int a=759-88*pin++,b=yl_wire(a,x);
        yl_print(fb,a-36,b+7,73,56,(i%5)-2,5-i%12,negatives[i],1);
        YT(a-1,b-9,a+1,b+16,9,8,1);YT(a-2,b-8,a,b+15,4,2,0);
        YD(a,b+4,3,1);YD(a,b+4,1,0);
    }
    if(view)return;
    yl_print(fb,518,342,160,95,-71,29,negatives[(seed+9)%16],0);
    yl_print(fb,681,323,162,92,-42,14,negatives[(seed+2)%16],0);
    yl_print(fb,562,389,181,109,-16,-27,negatives[seed%16],mask&1);
}

/* The little night cat, large enough now to see the ink spot on her lip.
 * Cut the white guard hairs back out of a solid, dark silhouette. */
static void yl_cat(uint8_t *fb){
    /* Near shoulder and haunch. */
    YP(1,{564,256},{659,245},{695,280},{719,295},{746,301},{775,316},
       {806,344},{804,500},{530,500},{534,464},{555,431},{554,394},
       {550,372},{555,347},{559,325},{553,289});
    for(int i=0;i<74;i++){
        int a=673+yl_noise(i,1,131);
        int b=259+(a-673)*6/10+yl_noise(i,2,12);
        YT(a,b,a+13+yl_noise(i,3,16),b+14,2,1,1);
        if(i%4==0)YL(a,b+5,a+21,b+19,0);
    }
    YT(682,278,719,299,4,1,0);YT(726,296,770,317,2,1,0);
    YT(760,311,799,342,4,1,0);
    /* White bib, a curl over her elbow and the forefeet. */
    YP(0,{555,294},{632,307},{603,319},{620,331},{600,329},{630,359},
       {611,354},{626,385},{611,371},{615,397},{599,378},{605,414},
       {597,402},{591,447},{575,464},{562,449},{557,430},{553,398},
       {544,378},{550,378},{545,353},{550,359},{547,334},{553,343});
    for(int i=0;i<56;i++){
        int a=yl_noise(i,23,66)+551,b=yl_noise(i,33,103)+311;
        if(a<580)YT(a,b,a-yl_noise(i,10,11),b+17,2,1,0);
        else YT(a,b,a+yl_noise(i,10,17),b+22,yl_noise(i,19,3)+1,1,i%5==0);
    }
    for(int i=0;i<50;i++){
        int a=626+yl_noise(i,12,72),b=310+yl_noise(i,6,85);
        if(i%4==1)b+=44;
        YT(a,b,a+yl_noise(i,13,11)-3,b+4+yl_noise(i,38,18),i%7==0?2:1,1,0);
    }
    for(int i=0;i<2;i++){
        int a=539+i*76,b=451+i*15;
        YE(a+10,b,42,19,1);YE(a+12,b-5,34,14,0);
        for(int j=0;j<3;j++){
            YE(a-12+j*13,b-1,11,11,1);YE(a-12+j*13,b-4,10,12,0);
            YA(a-13+j*13,b,9,61,131,1,1);
        }
        YT(a+12,b-13,a+29,b-44,17,1,0);
        for(int j=0;j<9;j++)YL(a+14+j*3,b-16,a+24+j*3,b-28-j,0);
    }
    /* The tail reaches into the light. */
    YP(1,{803,385},{773,398},{746,418},{715,427},{674,428},{662,432},
          {659,443},{675,450},{729,456},{769,450},{803,437});
    YP(0,{802,382},{782,394},{760,411},{748,416},{724,423},{703,424},
       {683,421},{669,423},{664,433},{668,441},{696,443},{731,439},{755,431},
       {789,411},{804,399});
    YP(1,{802,385},{783,397},{749,419},{723,425},{699,427},{697,441},{735,440},
       {773,429},{804,408});
    for(int i=0;i<42;i++){
        int a=674+yl_noise(i,16,102),b=428+yl_noise(i,29,21);
        if(a>725)b-=(a-725)/3;
        YT(a,b,a+8,b-yl_noise(i,35,5),i%5?1:2,1,a>698?0:1);
    }
    /* High ears and the turn of the skull. */
    YP(1,{556,241},{549,215},{546,172},{550,162},{588,190},{604,189},
       {631,192},{667,161},{695,145},{695,170},{684,217},{674,237},
       {683,258},{674,251},{685,274},{668,263},{676,280},{657,277},
       {661,291},{624,300},{604,315},{560,320},{538,314},{525,298},
       {515,292},{514,281},{508,273},{531,252},{533,232},{543,220});
    YP(0,{550,171},{580,197},{561,214},{553,206});
    YP(1,{554,175},{581,203},{566,198},{556,208},{564,192},{556,195});
    YT(550,167,558,213,2,1,0);
    YP(0,{637,207},{666,172},{690,153},{685,174},{671,223},{657,218});
    YP(1,{645,203},{662,179},{684,161},{676,186},{676,204},{658,224});
    YT(691,151,680,193,3,1,0);YT(681,195,667,228,2,1,0);
    for(int i=0;i<23;i++){
        int a=645+yl_noise(i,1,23),b=204+yl_noise(i,32,22);
        YT(a,b,a+yl_noise(i,7,26)-10,b-yl_noise(i,8,37),i%4?1:2,1,i%3==2);
    }
    YT(582,194,603,189,3,1,0);YT(596,192,631,196,3,1,0);
    for(int i=0;i<32;i++){
        int a=559+yl_noise(i,42,73),b=193+yl_noise(i,27,25);
        YT(a,b,a+yl_noise(i,28,11),b-yl_noise(i,29,12),i%6?1:2,1,0);
    }
    /* The nearer cheek and brow have bands of reflected light. */
    for(int i=0;i<73;i++){
        int a=614+yl_noise(i,74,51),b=227+yl_noise(i,8,48);
        int d=yl_noise(i,82,10)+4;
        if(a>642&&b<250)YT(a,b,a+d,b+d/2,1,1,0);
        else if(i%3==0)YT(a,b,a+d,b-d/2,1,1,0);
    }
    for(int i=0;i<44;i++){
        int a=547+yl_noise(i,14,42),b=335+yl_noise(i,6,94);
        int d=yl_noise(i,15,17)+6;
        if(a>573||i%6==0)YT(a,b,a+d/4,b+d,1,1,1);
        else YT(a,b,a-d/3,b+d,1,1,0);
    }
    for(int i=0;i<110;i++){
        int a=704+yl_noise(i,34,96),b=311+yl_noise(i,27,132);
        int d=yl_noise(i,19,16)+4;
        if((a+b)%3&&b>320+(a-739)/2&&b<399)
            YT(a,b,a+d/2,b+d,1,1,0);
    }
    /* White blaze, chin and whisker pads. */
    YP(0,{516,270},{541,256},{554,234},{568,215},{565,233},{567,250},
        {582,267},{596,267},{586,276},{614,270},{601,281},{625,276},
        {602,297},{617,293},{593,310},{562,316},{543,309},{534,297},
        {524,295},{518,291});
    YE(549,282,24,17,0);YE(529,283,13,11,0);
    YT(557,239,564,210,5,1,0);
    for(int i=0;i<31;i++){
        int a=581+yl_noise(i,33,45),b=270+yl_noise(i,11,43);
        YT(a,b,a+yl_noise(i,4,26),b-yl_noise(i,16,17),i%5?1:3,1,i%6==0);
    }
    /* Scalloped lids. The pupils look back up to Kas. */
    YT(534,224,526,248,4,1,0); YT(536,223,545,214,3,1,0);
    YP(0,{534,236},{543,231},{554,237},{554,245},{551,250},{545,253},{537,248});
    YP(0,{571,243},{575,234},{584,230},{596,227},{607,229},
       {602,241},{593,249},{584,251},{576,249});
    YT(570,242,578,233,3,1,1);YT(585,228,610,226,3,1,1);
    YE(542,240,5,8,1);YE(583,239,7,10,1);
    for(int i=0;i<8;i++)YL(591+i*2,229,589+i*2,231+yl_noise(i,7,4),1);
    YT(573,242,577,235,3,1,1);YT(574,237,591,228,2,1,0);
    YT(543,229,553,234,1,2,1);YT(550,240,546,235,1,2,1);
    YD(540,238,2,0);YD(580,236,2,0);YD(586,241,1,0);
    YT(575,251,589,255,2,1,0);YT(597,248,612,236,2,1,0);
    YT(571,226,604,215,2,1,0);YT(543,223,556,228,2,1,0);
    for(int i=0;i<6;i++){
        int a=589+yl_noise(i,29,21);
        YL(a,222,a+yl_noise(i,9,16),212-yl_noise(i,4,17),0);
    }
    /* Nose, philtrum and one spot of black. */
    YP(1,{509,271},{518,268},{536,269},{529,276},{521,281},{515,278});
    YL(513,271,527,270,0);YT(521,277,525,288,2,1,1);
    YT(525,287,518,290,2,1,1);YT(525,287,535,295,2,1,1);
    YT(535,295,553,292,2,1,1);YD(543,295,3,1);
    YT(539,301,566,305,2,1,1);YT(551,312,576,310,3,1,1);
    for(int i=0;i<28;i++){
        int a=548+yl_noise(i,19,36),b=307+yl_noise(i,18,10);
        YT(a,b,a+2+yl_noise(i,5,7),b-2-yl_noise(i,19,3),i%4?1:2,1,i%3==0);
    }
    for(int i=0;i<15;i++)YD(539+yl_noise(i,1,23),276+yl_noise(i,2,13),1,1);
    for(int i=0;i<7;i+=2){
        int a=549+yl_noise(i,77,18),b=276+i*2,h=i*4-10;
        YL(a,b,a+49,b+h-5,1);YL(a+49,b+h-5,a+90,b+2*h+3,1);
        YL(a,b-1,a+49,b+h-6,0);YL(a+49,b+h-6,a+90,b+2*h+2,0);
        if(i!=2){
            YL(519,b,489,b+h-5,0);YL(489,b+h-5,454,b+2*h,0);
            YL(519,b+1,489,b+h-4,1);YL(489,b+h-4,454,b+2*h+1,1);
        }
    }
}

static void yr_portrait(uint8_t *fb,int view,int day,int season,int seed,int mask){
    yl_room(fb,view,season,day,seed,mask);
    const uint8_t *src=plates_buf()+(view?41:24)*KAS_FB_BYTES;
    for(int y=0;y<480;y++){
        int last=view?527:413;
        if(!view&&y>=280){
            last=y<323?413+(y-280)*2:y<371?497-(y-323)/2:y<425?473-(y-371)/2:446-(y-425)/2;
        }
        for(int x=0;x<last;x++)kas_px(fb,x,y,kas_px_get(src,view?x:x+168,y));
    }
    if(view)yl_cat(fb);
    else{
        /* A contact print slips across the flap, under her thumb. */
        int n=day>=1461?15:day*16/1461;
        int k=((unsigned)mask>>n)&1u;
        yl_print(fb,317,306,56,45,-24,2,184,k);
        YT(287,339,307,332,2,1,1);
        YT(284,331,291,338,3,2,0);
        YT(278,324,291,335,2,1,1);
    }
}
#undef YP
#undef YL
#undef YT
#undef YD
#undef YE
#undef YR
#undef YC
#undef YA
