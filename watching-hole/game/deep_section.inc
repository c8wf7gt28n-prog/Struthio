/* The night rounds, drawn in the same world coordinates as the streets.
 * Two stations on each floor. One belongs to the district's trade, the
 * other to the particular room in night_sites.csv. Only the enclosing
 * walls are cut away as the camera turns. No advancing the clock here. */
#define NB sc_box
#define NT sc_tube
#define NL sc_line
#define NQ sc_quad
#define ND sc_disk
#define NR sc_ring

/* A polished edge on a heavier stroke. */
static void nc_rod(int x,int y,int z,int u,int v,int h,int width){
    NL(x,y,z,u,v,h,width,0);
    NL(x,y,z,u,v,h,hi(1,width-2),16);
}
/* A spun metal or glazed vessel. Shade each facet on its own normal. */
static void nc_flare(int x,int y,int z,int foot,int neck,int h,int light){
    for(int a=0;a<256;a+=16){
        int b=a+16;
        NQ(x+cosine(a,foot),y+sine(a,foot),z,x+cosine(b,foot),y+sine(b,foot),z,
           x+cosine(b,neck),y+sine(b,neck),z+h,x+cosine(a,neck),y+sine(a,neck),z+h,
           light-cosine(a-18,6));
    }
    NR(x,y,z,2,foot,1,1);
    NR(x,y,z+h,2,neck,2,1);
    NR(x,y,z+h+1,2,neck,1,16);
}
static void nc_post(int x,int y,int z,int h,int radius){
    NT(x,y,z,2,h,radius,10);
    NT(x,y,z,2,6,radius+4,8);
    NT(x,y,z+h-6,2,5,radius+3,14);
}
static void nc_table(int x,int y,int w,int l,int h){
    for(int i=-1;i<=1;i+=2){
        int a=x+(w-6)*i;
        for(int j=-1;j<=1;j+=2)nc_post(a,y+j*(l-5),0,h-6,3);
        nc_rod(a,y-l+4,12,a,y+l-4,12,4);
        NB(x-w,y+i*(l-4),h-12,x+w,y+i*(l-1),h-6,6);
    }
    NB(x-w,y-l,h-6,x+w,y+l,h,12);
    for(int j=-l+9;j<l-3;j+=9)NL(x-w,y+j,h,x+w,y+j,h,1,4);
}
static void nc_frame(int x,int y,int w,int z,int h){
    for(int i=-1;i<=1;i+=2){
        nc_post(x+i*w,y,z,h,4);
        nc_rod(x+i*w,y,z+h-25,x+i*(w-20),y,z+h-6,4);
    }
    NB(x-w-6,y-5,z+h-7,x+w+6,y+5,z+h,10);
}
static void nc_wheel(int x,int y,int z,int r,int turn){
    NR(x,y,z,1,r,6,0);
    NR(x,y,z,1,r,2,16);
    NR(x,y,z,1,r-4,1,14);
    for(int i=0;i<256;i+=32){
        int a=i+turn;
        nc_rod(x,y,z,x+cosine(a,r),y,z+sine(a,r),3);
    }
    NT(x,y-5,z,1,10,lo(8,r/3),12);
    for(int j=-6;j<=6;j+=12)ND(x,y+j,z,1,3,0);
}
static void nc_dial(int x,int y,int z,int r,int a,int b){
    NT(x,y-6,z,1,12,r+2,5);
    for(int i=-1;i<=1;i+=2){
        int v=y+7*i;
        ND(x,v,z,1,r,16);NR(x,v,z,1,r,3,0);NR(x,v,z,1,r-3,1,6);
        for(int k=0;k<12;k++){
            int u=k*256/12,t=r-(k%3?6:9);
            NL(x+cosine(u,r-3),v,z+sine(u,r-3),x+cosine(u,t),v,z+sine(u,t),k%3?1:2,0);
        }
        NL(x,v,z,x+cosine(a,r-5),v,z+sine(a,r-5),2,0);
        if(b>=0)NL(x,v,z,x+cosine(b,r*3/5),v,z+sine(b,r*3/5),4,1);
        ND(x,v+i,z,1,3,0);
    }
}
static void nc_time(int x,int y,int z,int r,int minute){
    nc_dial(x,y,z,r,64-minute%60*256/60,320-minute%720*256/720);
}
static void nc_ladder(int x,int y,int height,int wrap){
    for(int j=-14;j<=14;j+=28)nc_rod(x+j,y,0,x+j,y,height,6);
    for(int z=8;z<=height;z+=11){
        nc_rod(x-14,y,z,x+14,y,z,4);
        if(z==wrap)for(int k=-10;k<=10;k+=3)NT(x+k,y,z,0,2,3,k%2?6:14);
    }
}
static void nc_cup(int x,int y,int z){
    NT(x,y,z,2,12,7,16);ND(x,y,z+12,2,5,0);NR(x+7,y,z+6,1,4,2,15);
}
static void nc_case(int x,int y,int z,int w,int h,int light){
    NB(x-w,y-12,z,x+w,y+12,z+h,light);
    for(int i=-1;i<=1;i+=2){
        int u=x+i*(w-6);
        NB(u-1,y-13,z,u+1,y+13,z+h+1,4);
        NB(x-4,y+i*12,z+h/2-3,x+4,y+i*14,z+h/2+4,14);
        ND(x,y+i*15,z+h/2,1,2,0);
    }
}
static void nc_letter(int x,int y,int z,int cross){
    NB(x-13,y-8,z,x+13,y+8,z+2,16);
    for(int i=-1;i<=1;i+=2)
        NL(x+i*12,y-7,z+3,cross?x-i*12:x,y+5,z+3,cross?2:1,0);
    ND(x,y+4,z+3,2,2,3);
}
static void nc_chain(int x,int y,int z,int top){
    for(int k=z+3;k<top;k+=6)NR(x,y,k,((k-z)/6)&1,4,2,14);
}
static void nc_bowl(int x,int y,int z,int radius,int h,int fill){
    nc_flare(x,y,z,radius*2/3,radius,h,12);
    ND(x,y,z+h-1,2,radius-1,fill);
    NR(x,y,z+h,2,radius-3,1,16);
}
/* The landing has the same handrail at all three levels. The dial at
 * Dispatch belongs to this exchange. A delivered letter sits in its tray. */
static void nc_landing(int x,int y,int d,int deck){
    NB(x-52,y-35,0,x+52,y+36,7,10);
    NB(x-47,y-31,7,x-5,y+17,9,0);
    for(int a=0;a<6;a++)NL(x-44+a*7,y-29,10,x-44+a*7,y+15,10,1,6);
    nc_ladder(x-27,y-23,149,deck?8:140);
    for(int j=-1;j<=1;j+=2){
        int u=x-26+j*21;
        nc_post(u,y+18,6,45,3);nc_rod(u,y+18,50,u,y-24,50,5);
        nc_rod(u,y-24,9,u,y-24,53,4);
    }
    if(deck==0){
        int done=readout(45,d),n=done?3:readout(44,d);
        NB(x-4,y-29,7,x+48,y+18,93,6);
        NB(x-8,y-33,91,x+52,y+22,99,11);
        for(int j=0;j<3;j++){
            int a=x+7+15*j;
            nc_post(a,y-5,99,26,4);
            NT(a,y-5,122,2,9,6,readout(41,d*3+j)?16:5);
        }
        for(int j=-1;j<=1;j+=2){
            int v=y-6+25*j;
            ND(x+22,v,58,1,23,0);
            nc_wheel(x+22,v+3*j,58,19,n*9);
            for(int i=0;i<3;i++)ND(x+7+i*15,v,85,1,4,i<n?16:2);
            NB(x+2,v,24,x+41,v+j*2,33,12);
            NB(x+6,v+2*j,27,x+37,v+j*3,30,0);
        }
        NB(x-9,y+18,21,x+49,y+39,26,11);
        if(done)nc_letter(x+22,y+30,26,0);
    }else{
        for(int k=0;k<6;k++){
            int h=9+9*k,t=y+27-10*k;
            NB(x-1,t,h,x+50,t+10,h+7,8+(k&1)*5);
            if(k%2==0)nc_post(x+47,t+3,h,36,2);
        }
        nc_rod(x+47,y+34,43,x+47,y-24,97,5);
        if(deck==1){
            nc_post(x+18,y-23,61,60,7);
            nc_wheel(x+18,y-12,108,21,0);
        }else for(int i=0;i<4;i++)NT(x+8+10*i,y+24,19,1,12,4,5+i*3);
    }
}

/* A second, narrower station for the sixteen trades. Different floor
 * levels use the same tooling, with the load at a different height. */
static void nc_trade(int x,int y,int d,int deck,int t){
    int h=91+deck*11+roll(817,14);
    NB(x-26,y-32,0,x+26,y+32,6,6);
    switch(d){
    case 0: /* Quay. Davit, pulley, manrope and cork belt. */
        nc_post(x,y-24,6,h,6);
        NT(x,y-30,h,1,61,5,11);
        nc_rod(x,y-24,h-36,x,y+18,h,6);
        nc_wheel(x,y-14,h-32,17,t);
        nc_chain(x,y+23,h-40,h);
        NR(x,y+23,h-57,1,18,12,0);NR(x,y+23,h-57,1,18,9,16);
        for(int i=0;i<256;i+=64)
            NL(x+cosine(i,13),y+23,h-57+sine(i,13),x+cosine(i,23),y+23,h-57+sine(i,23),4,0);
        break;
    case 1: /* Laundry. Riveted copper with a steam manifold. */
        NT(x,y,6,2,h-24,23,8);
        nc_flare(x,y,h-18,23,8,17,11);
        nc_post(x,y,h-1,23,7);
        for(int j=12;j<h-15;j+=27)NT(x,y,j,2,4,25,12);
        nc_dial(x,y+23,h-36,15,15+t%110,-1);
        break;
    case 2: /* Dredger. A twin jawed grab on chains. */
        nc_frame(x,y,22,6,h);
        for(int i=-1;i<=1;i+=2){
            int u=x+18*i;
            nc_chain(u,y,h-45,h);
            NQ(x,y-20,h-74,u,y-20,h-53,u,y+20,h-53,x,y+20,h-74,9+5*i);
            nc_rod(x,y,h-31,u,y,h-55,6);
            for(int j=-18;j<=18;j+=6)NL(x,y+j,h-74,x-i*4,y+j,h-80,3,14);
        }
        NT(x,y-5,h-30,1,10,7,11);
        break;
    case 3: /* Whisper Vault. Opposed speaking trumpets. */
        for(int i=-1;i<=1;i+=2){
            int u=x+i*11,v=y+i*11,z=h-21+i*17;
            nc_post(u,v,6,z-5,4);
            for(int j=0;j<5;j++)NT(u,v,z+j*5,2,5,4+j*2,12);
            ND(u,v,z+25,2,10,0);NR(u,v,z+25,2,10,1,16);
            for(int j=20;j<z-7;j+=7)NT(u,v,j,2,2,5,15);
        }
        break;
    case 4:case 10:case 12: /* Salt leaves, weir roses, brass keys. */
        nc_bowl(x,y,6,25,31,1);
        for(int j=0;j<11;j++){
            int a=j*97+d*5,u=x+cosine(a,21),v=y+sine(a,21),z=h-j*5;
            int m=x+cosine(a,7),n=y+sine(a,7);
            nc_rod(x,y,32,m,n,z-18,4);nc_rod(m,n,z-18,u,v,z,3);
            if(d==12){
                NR(u,v,z-5,1,5,2,16);NL(u,v,z-10,u,v,z-27,3,14);
                NL(u,v,z-25,u+6,v,z-25,4,16);
            }else if(d==4){
                NQ(u,v,z,u-5,v+2,z+10,u+4,v+3,z+21,u+6,v+1,z+10,j%3?14:4);
                NL(u,v,z,u+3,v+2,z+16,1,0);
            }else{
                for(int i=0;i<256;i+=52)ND(u+cosine(i,5),v,z+sine(i,5),1,4,16);
                ND(u,v+1,z,1,4,1);ND(u,v-1,z,1,4,1);
            }
        }
        break;
    case 5: /* Carbon. Rail tipper heaped with coal. */
        for(int i=-16;i<=16;i+=32){
            NB(x+i-3,y-32,6,x+i+3,y+32,12,11);
            for(int j=-18;j<=18;j+=36)NT(x+i-4,y+j,22,0,8,11,7);
        }
        NB(x-22,y-26,26,x+22,y+26,56,9);
        for(int j=0;j<23;j++){
            int u=x-17+roll(712+j,35),v=y-21+roll(876+j,42);
            NB(u-4,v-5,56,u+4,v+5,60+roll(j,16),roll(93+j,6));
        }
        break;
    case 6: /* Ward. Double sided pivoting mirror. */
        nc_frame(x,y,22,6,h);NT(x-21,y,h-37,0,42,3,8);
        for(int i=-1;i<=1;i+=2){
            ND(x,y+i*4,h-37,1,22,16);NR(x,y+i*4,h-37,1,21,4,0);
            for(int k=-8;k<=8;k+=8)NL(x-8+k,y+i*5,h-47,x+8+k,y+i*5,h-27,2,8);
        }
        NB(x-19,y-24,28,x+19,y+24,35,13);
        break;
    case 7: /* Terminal Nine. Twin signals and a semaphore. */
        nc_post(x,y,6,h+18,5);
        NB(x-15,y-8,h-62,x+15,y+8,h+4,5);
        for(int j=0;j<3;j++)for(int i=-1;i<=1;i+=2){
            int z=h-8-21*j;
            ND(x,y+i*9,z,1,9,0);ND(x,y+i*10,z,1,6,j==deck?16:4);
        }
        nc_rod(x,y,h+12,x+26,y,h+12-deck*8,7);
        break;
    case 8: /* Market. Stacked slatted crates with pears. */
        for(int k=0;k<3;k++){
            int z=6+k*23;
            NB(x-22,y-24,z,x+22,y+24,z+20,7);
            for(int j=0;j<3;j++)NB(x-24,y-26,z+j*7,x+24,y+26,z+j*7+4,11);
        }
        for(int i=-1;i<=1;i++)for(int j=-1;j<=1;j++){
            int u=x+14*i,v=y+14*j;
            nc_flare(u,v,73,7,3,12,14);NL(u,v,85,u+2,v,90,2,0);
        }
        break;
    case 9: /* Kilns. A cooling rack. */
        for(int i=-1;i<=1;i+=2)nc_post(x+21*i,y,6,h,4);
        for(int j=18;j<h-8;j+=27){
            NB(x-24,y-24,j,x+24,y+24,j+4,8);
            for(int i=-1;i<=1;i+=2)for(int k=-1;k<=1;k+=2)nc_cup(x+9*i,y+11*k,j+4);
        }
        break;
    case 11: /* Mill. Paper curls down between polished rollers. */
        nc_frame(x,y,23,6,h);
        for(int i=0;i<3;i++){
            int v=y+(i&1?12:-5),z=h-17-i*29;
            NT(x-27,v,z,0,54,10,14);
            NQ(x-15,v,z+10,x+15,v,z+10,x+15,y+23,z-21,x-15,y+23,z-21,16);
            for(int k=0;k<4;k++)NL(x-11,v+4+k*4,z+7-k*6,x+8,v+4+k*4,z+7-k*6,1,0);
        }
        break;
    case 13: /* Glass. Slender long-necked bottles. */
        nc_table(x,y,24,28,38);
        for(int j=0;j<4;j++){
            int u=x+(j%2?11:-11),v=y+(j/2?13:-13),z=60+roll(712+j,29);
            NT(u,v,38,2,z-38,10,12);nc_flare(u,v,z,10,4,9,12);
            nc_post(u,v,z+9,22,3);NL(u-3,v-10,45,u-3,v-10,z,2,16);
        }
        break;
    case 14: /* Foundry. The bell swings clear of the yoke. */
        nc_frame(x,y,23,6,h);
        nc_chain(x,y,h-24,h);nc_flare(x,y,h-48,18,11,25,10);
        nc_flare(x,y,h-58,24,18,10,12);NT(x,y,h-70,2,44,3,4);
        NT(x,y,h-75,2,10,6,13);
        break;
    case 15: /* Roofs. A louvred cupola and a vane. */
        nc_post(x,y,6,h-44,5);
        for(int j=0;j<6;j++)NB(x-20,y-20,h-53+6*j,x+20,y+20,h-50+6*j,10);
        nc_flare(x,y,h-20,29,2,22,13);
        NT(x,y,h,2,14,2,15);
        nc_rod(x-24,y,h+13,x+25,y,h+13,4);
        NQ(x-24,y,h+2,x-10,y,h+9,x-10,y,h+17,x-24,y,h+24,15);
        break;
    }
}

static void nc_seat(int x,int y,int light){
    nc_post(x,y,0,25,6);
    NB(x-15,y-11,24,x+15,y+11,30,light);
    for(int i=-1;i<=1;i+=2){
        int u=x+i*12;
        nc_rod(u,y+9,21,u,y+9,65,5);nc_rod(u,y-9,30,u,y-9,42,3);
        nc_rod(u,y-9,42,u,y+9,42,4);
    }
    NB(x-13,y+8,49,x+13,y+13,65,light);
    NL(x-9,y+14,57,x+9,y+14,57,2,0);
}
static void nc_screen(int x,int y,int z,int h,int blind){
    nc_frame(x,y,49,z,h);
    NB(x-44,y-3,z+5,x+44,y+3,z+h-8,blind?6:16);
    int top=z+h-9;
    if(blind){
        for(int b=z+9;b<top;b+=6)NB(x-43,y-5,b,x+43,y+5,b+3,9);
    }else{
        for(int j=-1;j<=1;j+=2){
            int v=y+j*4;
            for(int k=-37;k<40;k+=16)
                NL(x+k-5,v,z+18,x+k+6,v,top-6,2,7);
        }
        for(int k=-22;k<=22;k+=22)NB(x+k-1,y-6,z+5,x+k+1,y+6,top,6);
        NB(x-44,y-6,top-22,x+44,y+6,top-19,4);
    }
}
static void nc_satchel(int x,int y,int z,int h,int cut){
    nc_flare(x,y,z,19,25,h/2,10);
    nc_flare(x,y,z+h/2,25,10,h-h/2,10);
    nc_flare(x,y,z+h,10,18,10,8);
    NT(x,y,z+h-3,2,4,14,15);
    for(int i=-1;i<=1;i+=2){
        int v=y+i*25;
        NL(x-1,y+10*i,z+h,x-3,v,z+h/2,cut?5:1,1);
        NL(x-3,v,z+h/2,x+4,y+19*i,z+1,cut?6:1,1);
        NB(x+5,y+i*14,z+h-18,x+16,y+i*15,z+h-3,16);
    }
}
/* Dispatch. Worktop height is forty-two. Machines with a slot
 * have a tray on both sides, the loose sheets only on one. */
static void nc_dispatch(int x,int y,int n,int minute){
    if(n!=1&&n!=3&&n!=15&&n!=21&&n!=24)nc_table(x,y,53,27,42);
    switch(n){
    case 1: /* Parcel wire with a travelling carriage. */
        nc_frame(x,y,51,0,138);
        nc_rod(x-51,y,116,x+51,y,116,4);
        for(int j=0;j<2;j++){
            int u=x-29+j*58+sine(minute*4,8),h=36+j*14;
            for(int i=-1;i<=1;i+=2)nc_wheel(u+i*10,y,124,9,minute*5);
            NB(u-15,y-5,104,u+15,y+5,110,8);
            nc_chain(u,y,h+23,104);NR(u,y,h+22,1,5,3,14);
            nc_case(u,y,h,19,18,j?6:13);
        }
        break;
    case 2:case 5: /* Glue stirrer or wax die. */
        nc_bowl(x-16,y,42,22,n==2?36:14,3);
        if(n==2){
            NB(x-24,y-4,73,x-6,y+2,97,16);
            for(int j=0;j<3;j++)NL(x-21,y+3,91-j*4,x-10,y+3,91-j*4,1,0);
        }else{
            nc_post(x+31,y,42,73,7);NT(x-16,y,110,0,48,6,12);
            nc_post(x-16,y,67,45,5);NT(x-16,y,64,2,6,14,9);
            nc_wheel(x+31,y+11,93,16,17);
        }
        nc_letter(x+12,y+12,42,0);
        break;
    case 3:case 24:
        nc_satchel(x-15,y,0,79,n==24);nc_satchel(x+28,y+16,0,47,0);
        for(int i=0;i<11;i++)ND(x-6+roll(i,33),y+27+roll(i+11,22),2,2,2,i&1?1:16);
        break;
    case 4:case 19:case 26: /* The plan. At Route Table it stands in relief. */
        NB(x-45,y-23,42,x+45,y+23,45,16);
        for(int i=0;i<24;i++){
            int u=x-41+i%8*11,v=y-19+i/8*14;
            NB(u,v,45,u+8,v+11,n==26?52+roll(i,29):46,roll(i+78,10)+2);
            if(n==26&&i%5==1)NT(u+3,v+4,48,2,38,2,13);
        }
        if(n==4)nc_screen(x,y-23,43,79,0);
        if(n==19)for(int j=-2;j<=2;j++)
            nc_rod(x+j*12,y-16,48,x+j*12+12,y+21,48,3);
        break;
    case 6:case 7:case 20:case 22: /* Shelves, pigeonholes, open cash drawer. */
        for(int j=0;j<4;j++){
            int z=42+j*19,w=n==22?48-8*j:48;
            NB(x-w,y-17,z,x+w,y+12,z+4,10);
            for(int u=x-w;u<=x+w;u+=n==7?16:24){
                NB(u-1,y-17,z+4,u+1,y+12,z+19,6);
                if(u>x+w-15)continue;
                int v=(n==20&&j==1&&u==x)?y+17:y;
                if(n==6){
                    NB(u+2,v-6,z+4,u+14,v+6,z+14-j,14);
                    NQ(u,v-8,z+14-j,u+8,v-8,z+19,u+8,v+8,z+19,u,v+8,z+14-j,4);
                }else if(roll(u+j,4)){
                    NB(u+2,v-10,z+4,u+14,v+10,z+13,13);
                    NL(u+5,v+11,z+8,u+11,v+11,z+8,2,1);
                }
            }
        }
        if(n==7)nc_case(x+19,y+23,50,16,24,6);
        break;
    case 8:case 28:case 31:
        nc_screen(x,y-16,42,88,n==31);
        if(n==28)nc_seat(x,y+36,10);
        if(n==31)nc_letter(x,y-7,42,0);
        nc_cup(x-31,y+9,42);
        break;
    case 9:case 29:
        NB(x-37,y-20,42,x+23,y+17,103,9);
        for(int i=-1;i<=1;i+=2){
            int v=y-1+19*i;
            NB(x-32,v,55,x+17,v+2*i,67,13);
            NB(x-28,v+2*i,60,x+12,v+3*i,64,0);
            for(int j=0;j<3;j++)ND(x-22+14*j,v+i,82,1,5,14);
        }
        NT(x+20,y,78,0,20,5,8);
        nc_wheel(x+34,y+6,78,18,minute);
        if(n==9){
            NQ(x-25,y+20,62,x+8,y+20,62,x+8,y+38,34,x-25,y+38,34,16);
            for(int j=0;j<5;j++)NL(x-22,y+22+j*3,60-j*4,x+4,y+22+j*3,60-j*4,1,1);
        }else NT(x+29,y,42,2,17,7,12);
        break;
    case 10:case 18:
        nc_bowl(x,y,42,n==10?32:39,24,3);
        for(int i=0;i<5;i++)nc_letter(x-13+roll(i,25),y-13+roll(i+7,25),65+i*2,0);
        if(n==18){nc_post(x+37,y,42,58,5);NT(x+13,y,97,0,25,4,12);}
        break;
    case 11:
        nc_post(x-16,y-7,42,51,7);
        nc_flare(x-16,y-7,93,8,26,21,12);ND(x-16,y-7,114,2,23,0);
        nc_seat(x+16,y+38,13);
        nc_rod(x-16,y,93,x+16,y+40,63,3);
        break;
    case 12:case 14:case 30:
        nc_frame(x,y,48,42,77);
        if(n==14){
            for(int i=-44;i<=44;i+=7)NL(x+i,y,42,x+i,y,114,1,16);
            for(int j=45;j<112;j+=8)NL(x-45,y,j,x+45,y,j,1,1);
            nc_case(x,y-13,42,32,39,9);
        }else if(n==12){
            NB(x-43,y-4,81,x+43,y+4,112,4);
            for(int i=-1;i<=1;i+=2)for(int j=0;j<9;j++)
                NL(x-35+j*8,y+i*5,89,x-35+j*8,y+i*5,104-roll(j,6),3,16);
            nc_letter(x,y+9,42,0);
        }else for(int i=0;i<12;i++){
            int u=x-39+i*7,h=85+roll(i,16);
            NL(u,y,112,u,y,h,2,0);NB(u-2,y-3,h-10,u+3,y+3,h,i%3?7:15);
            NL(u,y,h-4,u+5,y,h-9,2,14);
        }
        break;
    case 13:
        nc_post(x,y,42,79,5);nc_dial(x,y,116,16,80,-1);
        for(int i=-1;i<=1;i+=2){
            int u=x+34*i,z=73+7*i;
            nc_rod(x,y,109,u,y,109+7*i,5);
            for(int k=-1;k<=1;k+=2)nc_rod(u,y,109+7*i,u+k*16,y,z,3);
            nc_bowl(u,y,z-7,17,7,3);
        }
        break;
    case 15: /* A small mail van on twin rails. */
        for(int i=-1;i<=1;i+=2){
            int v=y+18*i;
            NB(x-58,v-3,0,x+58,v+3,7,11);
            for(int k=-1;k<=1;k+=2)nc_wheel(x+25*k,v,21,14,minute*3);
        }
        NB(x-43,y-22,25,x+43,y+22,43,9);
        for(int j=-1;j<=1;j+=2){
            int v=y+18*j;
            for(int k=-1;k<=1;k+=2)nc_post(x+36*k,v,43,48,3);
            NB(x-35,v-2,43,x+33,v+2,58,11);
        }
        NB(x-46,y-25,90,x+46,y+25,96,8);
        nc_case(x-10,y,43,21,21,13);
        break;
    case 16:case 21:
        for(int i=-1;i<=1;i++){
            int z=n==21?0:42,u=x+i*33,k=3+roll(i+77,6);
            for(int j=0;j<k;j++)nc_letter(u,y,z+j*(n==21?9:4),n==16&&j!=k-1);
            if(n==21)NB(u-15,y-7,0,u+15,y+7,k*9-3,11);
        }
        break;
    case 17:case 25:case 27:
        NB(x-29,y-17,42,x+23,y+17,49,5);
        nc_letter(x-14,y,49,0);nc_letter(x+10,y,49,1);
        if(n==27)for(int i=-1;i<=1;i+=2)NR(x+12*i,y,54,1,6,3,16);
        else{
            NT(x+35,y,42,2,12,8,6);nc_rod(x+35,y,51,x+12,y+8,93,4);
            nc_seat(x,y+38,8);
            if(n==25)nc_screen(x,y-22,43,75,0);
        }
        break;
    case 23:
        nc_post(x,y,42,59,7);nc_time(x,y,99,34,minute);
        nc_letter(x,y+12,42,0);NT(x+32,y-10,42,2,22,10,8);
        break;
    }
}

static void nc_grate(int x,int y,int z,int w,int l){
    NB(x-w,y-l,z,x+w,y+l,z+3,0);
    for(int i=-w;i<=w;i+=6)NL(x+i,y-l,z+4,x+i,y+l,z+4,2,12);
    for(int i=-l;i<=l;i+=l)NL(x-w,y+i,z+4,x+w,y+i,z+4,3,16);
}
static void nc_pump(int x,int y,int n,int minute,int mm,int flow){
    int turn=flow?(minute*(2+lo(17,flow/3))+mm):0;
    int level=lo(40,(mm+10)/20);
    switch(n){
    case 1:case 6:case 12:case 17:case 31:
        nc_grate(x,y,1,54,36);
        if(n==6||n==12){
            for(int i=-1;i<=1;i+=2)NB(x-53,y+i*25,0,x+53,y+i*28,32,11);
            NB(x-53,y-25,6,x+53,y+25,27,3);
            if(n==6){
                int u=x+sine(turn/4,28);
                NQ(u-19,y,31,u+19,y,31,u+9,y,23,u-10,y,23,16);
                NQ(u-10,y,30,u,y,42,u+9,y,30,u,y-8,25,14);
            }else for(int i=-2;i<=2;i++)NT(x-45,y+10*i,33,0,90,6,i&1?7:14);
        }else{
            nc_frame(x,y-14,46,0,112);
            NT(x-42,y-14,92,0,84,9,12);
            for(int i=-36;i<=36;i+=6){
                int z=hi(5,level);
                if(n==1&&i%18)continue;
                int a=roll(i+53,7);
                NL(x+i,y-14,87,x+i,y+4,z,n==17?6:2,n==31?8:a+9);
                if(n==31)for(int j=15;j<85;j+=6)
                    NL(x-40,y-14+(85-j)/4,j,x+40,y-14+(85-j)/4,j,1,14);
                if(n!=31&&flow){
                    int h=z+(minute*11+a*5)%(80-z);
                    NL(x+i,y+5,h,x+i,y+4,h+6,2,16);
                }
            }
        }
        break;
    case 2:case 9:case 10:case 25: /* Instrument yokes. */
        nc_frame(x,y,50,0,134);
        NT(x-51,y,78,0,102,6,8);
        NT(x,y-18,78,1,36,8,14);
        if(n==9){
            for(int a=0;a<256;a+=32){
                int b=a+turn;
                NQ(x,y+9,78,x+cosine(b,38),y+9,78+sine(b,38),
                   x+cosine(b+19,38),y+9,78+sine(b+19,38),
                   x+cosine(b+27,9),y+9,78+sine(b+27,9),14);
            }
            for(int j=-1;j<=1;j+=2)for(int k=13;k<=43;k+=5)NR(x,y+j*14,78,1,k,1,k==43?16:6);
        }else if(n==10){
            for(int j=-1;j<=1;j+=2)nc_wheel(x,y+j*17,78,40,turn/2);
            for(int j=-2;j<=2;j++)NT(x+16*j,y,8,2,22,5,12);
        }else{
            if(n==25)nc_time(x,y,78,42,minute);
            else nc_dial(x,y,78,42,134-mm/6,-1);
            nc_post(x,y,0,43,9);nc_grate(x,y+25,1,42,9);
        }
        break;
    case 3:case 11:case 14:case 22:case 29:{
        int h=n==14?62:n==22?68:n==29?78:117;
        int r=n==11?13:n==14?43:n==22?7:29;
        nc_post(x,y,0,h,r);
        for(int i=12;i<h;i+=29)NT(x,y,i,2,4,r+3,12);
        if(n==3||n==11){
            nc_ladder(x,y-r-10,h+15,8);
            for(int j=-1;j<=1;j+=2){
                int u=x+j*(r+4);
                NT(u,y,7,2,h-10,5,15);
                NT(u,y,7,2,9+level*2,6,5);
                for(int k=12;k<h-5;k+=9)NT(u,y,k,2,1,7,1);
            }
        }else if(n==22){
            int a=26+sine(turn,6);
            nc_flare(x,y,h,4,a,27,12);nc_flare(x,y,h+27,a,a-5,17,13);
            nc_flare(x,y,h+44,a-5,2,12,13);
        }else if(n==29){
            NT(x,y,68,2,45+sine(turn,15),14,14);
            NT(x,y,104+sine(turn,15),2,9,23,7);
            nc_wheel(x,y+34,45,25,turn);
        }else{ND(x,y,h+1,2,36,2);NR(x,y,h+2,2,31,1,16);}
        break;
    }
    case 4:case 8:case 16:case 19:case 20:case 30:{
        int count=n==8?4:n==20?3:1;
        int r=count==1?17:7;
        for(int j=0;j<count;j++){
            int u=x+(j*2-count+1)*13,z=68+roll(j,38);
            nc_post(u,y+14,0,z,r);
            NT(u,y+14,z,1,-44,r,9);
            NT(u,y-24,z,1,-6,r+4,12);
            ND(u,y-31,z,1,r-2,1);
            if(count==1)for(int a=0;a<256;a+=32)
                ND(u+cosine(a,r+1),y-31,z+sine(a,r+1),1,2,16);
            if(n==20)nc_post(u,y-14,z,31,5);
            if(n==30||n==8)nc_wheel(u,y+17+r,z-25,r+7,turn);
            if(n==19)nc_dial(u,y+3,z+25,20,123,-1);
            if(n==16)for(int k=23;k<z-6;k+=5)NT(u,y+14,k,2,4,r+5,k&1?5:12);
        }
        nc_grate(x,y-18,0,45,14);
        break;
    }
    case 5:case 21:case 27:
        NT(x-47,y-18,78,0,94,7,9);
        for(int j=-1;j<=1;j++){
            int u=x+35*j;
            nc_post(u,y-18,0,86,5);NT(u,y-18,73,1,33,4,13);
            NT(u,y+14,64,2,10,5,11);
            if(n==21){
                NT(u,y+15,0,2,33,9,7);
                NB(u-8,y,0,u+8,y+16,12,9);
            }else{
                nc_bowl(u,y+13,4,14,25,4);NR(u+14,y+13,20,1,6,2,16);
            }
            int z=35+(turn+11*(j+1))%24;
            if(n==27&&j==1)NL(u,y+14,64,u,y+14,27,2,16);
            else NL(u,y+14,z,u,y+14,z+4,2,16);
        }
        break;
    case 7:case 15:case 18:case 24:case 28:{
        int h=42+level/2;
        nc_bowl(x,y,0,46,h,n==28?1:4);
        for(int j=6;j<40;j+=9)NR(x,y,h,2,j,1,j%2?8:14);
        if(n==18){
            nc_rod(x-47,y,h+5,x+47,y,h+5,4);
            for(int j=-3;j<=3;j++)NT(x+j*12,y,h,2,10,5,j&1?6:16);
        }else if(n!=28){
            nc_frame(x,y,50,0,123);nc_wheel(x,y,116,16,turn);
            if(n==24){
                NT(x,y,h,2,65,4,13);
                nc_rod(x,y,h+8,x+cosine(turn,37),y+sine(turn,37),h+1,6);
            }else{
                NL(x,y,114,x,y,h,1,16);NT(x,y,h+4,2,10,5,12);
            }
        }
        break;
    }
    case 13:case 23:
        nc_frame(x,y,49,0,145);
        nc_wheel(x,y,111,22,turn);nc_wheel(x,y,27,22,turn);
        for(int j=-1;j<=1;j+=2){
            int u=x+j*22;
            nc_chain(u,y,25,113);
            for(int i=0;i<3;i++){
                int z=18+(i*28+(j>0?turn:83-turn%84))%84;
                nc_bowl(u,y+5,z,n==13?7:13,n==13?7:17,2);
            }
        }
        break;
    case 26: /* Open walk-through pipe with jointed tiles. */
        for(int i=0;i<256;i+=8){
            int j=i+8,a=x+cosine(i,47),b=49+sine(i,47);
            int c=x+cosine(j,47),e=49+sine(j,47);
            for(int k=-36;k<36;k+=12)
                NQ(a,y+k,b,c,y+k,e,c,y+k+12,e,a,y+k+12,b,4+roll(i+k,11));
            if(i%32==0)NL(a,y-36,b,a,y+36,b,1,1);
        }
        for(int i=-36;i<=36;i+=18){
            NR(x,y+i,49,1,47,5,0);NR(x,y+i,49,1,47,2,16);
        }
        nc_grate(x,y,7,23,44);
        break;
    }
}

static void nc_lamp(int x,int y,int z,int h,int light){
    nc_post(x,y,z,h,3);NT(x,y,z+h-25,2,17,9,light);
    nc_flare(x,y,z+h-10,20,10,20,10);
    for(int j=0;j<256;j+=32)
        NL(x+cosine(j,20),y+sine(j,20),z+h-10,x+cosine(j,10),y+sine(j,10),z+h+10,1,0);
    NT(x,y,z+h+10,2,5,6,7);
}
static void nc_bed(int x,int y,int n,int minute){
    for(int i=-1;i<=1;i+=2){
        int u=x+i*47,h=i<0?69:51;
        for(int j=-1;j<=1;j+=2)nc_post(u,y+25*j,0,h,3);
        for(int j=-18;j<=18;j+=6)NL(u,y+j,29,u,y+j,h-5,2,12);
        NT(u,y-25,h-5,1,50,3,12);
    }
    NB(x-49,y-25,24,x+49,y+25,31,7);
    NB(x-45,y-23,31,x+45,y+23,39,15);
    NB(x-43,y-17,39,x-23,y+17,44,16);
    NB(x-17,y-24,39,x+45,y+24,43,5);
    for(int i=-1;i<=1;i+=2){
        int v=y+24*i;
        NQ(x-17,v,43,x+43,v,43,x+40,v+5*i,25,x-12,v+3*i,21,9);
        for(int j=0;j<6;j++)NL(x-12+j*10,v,44,x-10+j*10,v+5*i,24,1,15);
    }
    for(int i=-14;i<45;i+=7)NL(x+i,y-24,44,x+i,y+24,44,i<0?3:1,14);
    if(n==1){
        nc_frame(x,y-28,48,0,135);nc_time(x-8,y-28,103,24,minute);
    }else if(n==3||n==22){
        for(int i=0;i<8;i++)for(int j=0;j<6;j++){
            int u=x-13+7*i,v=y-20+j*7;
            if(roll(i+j*8,3))NL(u,v,45,u+5,v+5,45,2,16);
            NL(u,v+5,45,u+5,v,45,1,0);
        }
        if(n==22)NB(x+12,y+4,45,x+36,y+20,47,14);
    }else if(n==5||n==6){
        nc_screen(x,y-32,29,n==5?98:69,n==5);
    }else if(n==9){
        nc_post(x-46,y-26,68,68,3);nc_rod(x-46,y-26,132,x-21,y,129,4);
        nc_rod(x-21,y,129,x-21,y,79,3);NR(x-21,y,72,1,7,3,16);
    }else if(n==10)nc_case(x-24,y+39,0,19,22,10);
    else if(n==15){
        NT(x-28,y,48,0,55,9,13);nc_letter(x-13,y,56,0);
    }else nc_lamp(x+40,y-32,0,n==30?119:88,minute>=1080||minute<360?16:9);
}
static void nc_lodging(int x,int y,int n,int minute){
    switch(n){
    case 1:case 3:case 5:case 6:case 9:case 10:case 15:case 22:case 25:case 30:
        nc_bed(x,y,n,minute);
        break;
    case 2:case 7:
        nc_table(x,y,48,23,43);nc_screen(x,y-16,43,84,n==7);
        if(n==2){
            NT(x,y+7,43,2,22,8,16);nc_flare(x,y+7,65,8,4,7,16);
            NT(x,y+7,72,2,8,4,16);NT(x,y+7,80,2,3,6,3);
        }else nc_seat(x+12,y+29,8);
        break;
    case 4:case 11:case 18:case 31:
        nc_table(x,y,48,23,41);
        nc_seat(x,y+35,10);nc_cup(x+26,y+3,41);
        if(n==4){
            nc_bowl(x-7,y,41,18,6,16);ND(x-7,y,48,2,3,0);
            NL(x-31,y-13,43,x-31,y+14,43,3,0);
        }else if(n==18){
            NT(x-24,y,41,2,19,16,12);nc_flare(x-24,y,60,16,8,7,12);
            NR(x-24,y,65,1,17,4,1);nc_rod(x-12,y,48,x+5,y,69,6);
        }else{
            nc_lamp(x-33,y-9,41,62,16);nc_letter(x-1,y+7,41,0);
            if(n==11){
                nc_screen(x,y-23,41,87,0);
                for(int j=0;j<6;j++)NL(x-34,y-17,60+j*9,x+29-roll(j,17),y-17,60+j*9,2,0);
            }
        }
        break;
    case 8:case 12:
        nc_seat(x+25,y+6,9);
        if(n==8){
            NT(x-24,y,0,2,61,19,7);nc_post(x-24,y,61,78,7);
            for(int i=-1;i<=1;i+=2){
                int v=y+i*20;
                ND(x-24,v,33,1,13,0);
                for(int j=-8;j<=8;j+=5)NL(x-24+j,v,24,x-24+j,v,42,2,13);
            }
        }else{
            nc_table(x-23,y,21,22,53);
            for(int j=-1;j<=1;j+=2)
                NQ(x-44,y+22*j,53,x-2,y+22*j,53,x+5,y+28*j,4,x-47,y+28*j,13,15);
        }
        break;
    case 13:case 19:case 26:
        nc_frame(x,y-13,49,0,128);
        for(int j=0;j<4;j++){
            int z=8+j*28;
            NB(x-49,y-19,z,x+49,y+19,z+5,8);
            if(n==13)for(int k=0;k<8;k++){
                int u=x-39+k*11;
                NT(u,y-9,z+10,1,21,5,5+roll(k+j,9));
                NT(u,y-9,z+10,2,8,5,8);
            }else for(int i=-1;i<=1;i+=2){
                if(n==26)nc_case(x+i*23,y,z+5,21,18,8+roll(i+j*5,6));
                else NB(x+i*23-19,y-15,z+5,x+i*23+19,y+15,z+20,15);
            }
        }
        if(n==26)for(int i=-1;i<=1;i+=2)nc_chain(x+45*i,y+19,11,132);
        break;
    case 14:case 23:case 27:
        nc_table(x,y,44,22,40);
        nc_frame(x,y-10,35,40,93);
        NT(x-34,y-10,88,0,68,4,11);
        for(int j=-1;j<=1;j+=2){
            int v=y-10+j*4;
            ND(x,v,88,1,31,16);NR(x,v,88,1,31,5,0);
            NR(x,v,88,1,28,2,11);
            if(n==14){
                ND(x,v+j,98,1,9,1);ND(x,v+j,78,1,15,3);
                NL(x-10,v+j,75,x+11,v+j,75,3,16);
            }else for(int k=-9;k<=9;k+=9)NL(x-10+k,v,73,x+9+k,v,103,2,7);
        }
        if(n==27){
            NT(x,y-10,124,2,4,25,6);NT(x,y-10,128,2,16,16,7);
        }
        nc_cup(x-21,y+9,40);nc_seat(x,y+31,14);
        break;
    case 16:case 20:case 21:case 28:
        nc_frame(x,y,49,0,139);
        if(n==21||n==16){
            for(int j=0;j<12;j++){
                int u=x-46+j*8,h=n==21?19+roll(j,7):64+roll(j,42);
                if(n==21&&(j==5||j==6))continue;
                if(n==16&&!(j%3))continue;
                int k=roll(j+71,5);
                NQ(u,y,134,u+8,y,134,u+9+k,y+3,h,u+k,y+3,h,j%2?14:7);
                NL(u,y,133,u+k,y+3,h,1,0);
            }
            if(n==21){NL(x,y,135,x,y,82,2,16);NR(x,y,78,1,5,3,16);NL(x,y,73,x,y,54,3,15);}
        }else{
            NR(x,y,127,1,6,2,14);
            for(int i=-1;i<=1;i+=2){
                nc_rod(x,y,122,x+i*26,y,108,4);
                NQ(x,y,116,x+i*23,y,108,x+i*33,y,71,x+i*20,y,73,6);
                NQ(x,y,116,x+i*22,y,108,x+i*14,y,78,x,y,78,12);
                NQ(x,y,78,x+i*14,y,78,x+i*29,y,28,x,y,28,i>0?13:8);
            }
            for(int j=0;j<6;j++)ND(x,y,87+j*5,1,2,0);
        }
        break;
    case 17:
        nc_lamp(x,y,0,114,16);
        for(int j=0;j<3;j++)NT(x,y,j*7,2,7,30-6*j,9);
        NR(x,y,101,1,34,4,0);NR(x,y,101,1,34,1,16);
        break;
    case 24:
        nc_bowl(x,y,0,46,41,3);NR(x,y,41,2,36,1,16);
        NB(x-11,y-5,41,x+11,y+5,47,15);NL(x,y,47,x,y,63,1,16);
        NQ(x,y,63,x+9,y,55,x,y,53,x,y,53,15);
        nc_post(x-45,y-15,0,72,4);NT(x-45,y-15,69,0,21,4,13);
        break;
    case 29: /* Birdcage. The perch turns with the cage, never the camera. */
        nc_table(x,y,41,33,31);
        NT(x,y,31,2,7,32,12);NT(x,y,101,2,6,19,10);
        for(int i=0;i<256;i+=16){
            int u=x+cosine(i,31),v=y+sine(i,31);
            NL(u,v,38,u,v,81,2,12);
            NL(u,v,81,x+cosine(i,18),y+sine(i,18),101,2,15);
        }
        NR(x,y,81,2,31,3,16);NR(x,y,116,1,10,3,15);
        NT(x-30,y,57,0,60,2,15);
        NT(x-9,y,66,0,17,7,3);ND(x+9,y,74,1,6,16);
        NL(x+10,y,74,x+19,y,72,3,12);NL(x-7,y,65,x-21,y,73,5,13);
        break;
    }
}

static void deep_fixtures(int r){
    int d=(r-512)/96,deck=((r-512)/32)%3,site=(r-512)%32;
    /* Match the rotation in validate_world.py and the painted views.
     * The staircase stays in register from the counter to the beds. */
    int n=site?1+(site-1+11*d+7*deck)%31:0;
    int flip=site&&roll(419,2);
    int x=flip?189:131,y=site?145+roll(312,20):150;
    int minute=readout(3,0)%1440;
    int flow=readout(249,r);
    nc_trade(flip?94:226,146+roll(218,32),d,deck,flow?minute*3:0);
    if(!site)nc_landing(x,y,d,deck);
    else if(!deck)nc_dispatch(x,y,n,minute);
    else if(deck==1)nc_pump(x,y,n,minute,readout(241,r),flow);
    else nc_lodging(x,y,n,minute);

    /* Tickets remain on their own hook until collected. A room mark
     * belongs to the same little plate on every visit and in recall. */
    int holes=readout(49,r),bits=readout(31,r);
    if(holes||(bits&CHALK)){
        int u=202,v=239;
        nc_post(u,v,0,101,4);
        NB(u-19,v-5,40,u+19,v+5,96,5);
        if(holes&&!(bits&TICKET)){
            NB(u-14,v-6,59,u+14,v+6,90,16);
            for(int j=0;j<holes;j++)for(int i=-1;i<=1;i+=2)
                ND(u+(2*j-holes+1)*4,v+7*i,73,1,3,0);
        }
        NB(u-5,v-8,85,u+5,v+8,99,12);
        if(bits&CHALK)for(int j=-1;j<=1;j+=2)for(int i=-1;i<=1;i+=2)
            NL(u-6*i,v+6*j,43,u+6*i,v+6*j,56,2,16);
    }
}
#undef NB
#undef NT
#undef NL
#undef NQ
#undef ND
#undef NR
