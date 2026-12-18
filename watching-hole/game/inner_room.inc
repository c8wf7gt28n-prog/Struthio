/* The model and her later repairs persist in the cutaway. These are world
 * points, rendered with the original shadows, water and depth buffer.
 * Nothing here runs the simulation or writes into the selected turn. */
static void ir_spire(int x,int y,int top,int width){
    int z=top-width*3;
    sc_box(x-width,y-width,60,x+width,y+width,z,14);
    for(int i=65;i<z-4;i+=7)
        sc_box(x-width-1,y-width-1,i,x+width+1,y+width+1,i+2,6);
    sc_box(x-width-1,y-width-1,z-1,x+width+1,y+width+1,z+1,16);
    for(int a=0;a<256;a+=64){
        int u=cosine(a,width),v=sine(a,width),r=width-1;
        sc_quad(x+u-v,y+u+v,z+1,x+u+v,y+v-u,z+1,x,y,top,x,y,top,a?9:16);
        sc_line(x+u-v,y+u+v,z+1,x,y,top,1,1);
        sc_disk(x+u,y+v,z-width-1,!!v,r,0);
        sc_disk(x+u+(u!=0)*(u>0?1:-1),y+v+(v!=0)*(v>0?1:-1),z-width-1,!!v,r-1,16);
        sc_line(x+u*5/4,y+v*5/4,z-width-1,x+u*5/4,y+v*5/4,z-3,1,0);
    }
    sc_line(x,y,top,x,y,top+5,2,1);
    sc_line(x,y,top+4,x,y,top+6,1,16);
}
static void ir_worktable(int stage){
    /* Raised trestles straddle the low rail. The flood and the other
       possessions do not move when the cardboard goes up. */
    int x=236,y=255;
    nc_table(x,y,36,35,52);
    sc_box(x-33,y-32,52,x+33,y+32,55,16);
    for(int j=-1;j<=1;j+=2)
        nc_rod(x-30,y+j*28,14,x+30,y+j*28,40,3);
    if(stage<1){
        for(int i=-22;i<=22;i+=11){
            sc_line(x-30,y+i,56,x+30,y+i,56,1,7);
            sc_line(x+i,y-30,56,x+i,y+30,56,1,7);
        }
        sc_box(x-9,y-11,56,x+8,y+10,57,14);
        for(int i=-5;i<=5;i+=5)sc_line(x-6,y+i,58,x+6,y+i,58,1,2);
        return;
    }
    sc_box(x-30,y-30,55,x+30,y+30,57,0);
    for(int i=-1;i<=1;i+=2)for(int j=-1;j<=1;j+=2){
        int u=x+17*i,v=y+17*j;
        sc_box(u-12,v-12,57,u+12,v+12,60,15);
        if(stage<2||(i==1&&j==1))continue;
        for(int k=0;k<3;k++){
            int a=u-7+k*7,b=v-7*j,h=66+roll(12101+a+b,6);
            sc_box(a-3,b-4,60,a+3,b+4,h,14);
            for(int side=-1;side<=1;side+=2){
                int edge=a+side*4;
                sc_quad(edge,b-5,h,edge,b+5,h,a,b+5,h+4,a,b-5,h+4,side<0?1:10);
                sc_line(a,b+side*4,h-4,a,b+side*4,h-2,2,0);
            }
            sc_line(a,b-5,h+4,a,b+5,h+4,1,0);
        }
    }
    if(stage>=3){
        ir_spire(x-15,y-21,108,6);
        ir_spire(x+16,y-21,93,5);
        ir_spire(x-17,y+22,98,5);
    }
    if(stage>=4){
        for(int i=-1;i<=1;i+=2){
            int a=x+12*i;
            for(int j=-10;j<=10;j+=2){
                int z=65-pos(j)/2;
                sc_box(a-4,y+j,59,a+4,y+j+2,z,13);
                sc_line(a+4,y+j,z,a+4,y+j,z+6,1,1);
                sc_line(a+4,y+j,z+6,a+4,y+j+2,z+6-(j>=0?1:-1),1,0);
            }
        }
        sc_box(x-8,y-18,60,x+8,y-10,63,14);
    }
    if(stage>=5){
        sc_box(x+8,y+25,60,x+27,y+28,80,14);
        for(int j=24;j<=29;j+=5){
            sc_quad(x+10,y+j,63,x+25,y+j,63,x+25,y+j,78,x+10,y+j,78,0);
            sc_line(x+18,y+j,64,x+18,y+j,78,1,15);
        }
    }
    if(stage>=6){
        for(int a=14;a<=22;a+=8)for(int b=9;b<=17;b+=8)
            sc_line(x+a,y+b,60,x+a,y+b,b==9?77:67,2,1);
        sc_box(x+13,y+8,66,x+23,y+18,68,10);
        sc_box(x+13,y+8,72,x+23,y+10,76,16);
    }
}
static void ir_diverter(int wet){
    /* Folded gutter and the two curled lips of the tin. */
    sc_tube(36,181,0,2,35,7,7);
    sc_tube(36,181,34,2,4,10,15);
    nc_flare(36,181,38,7,21,19,12);
    sc_disk(36,181,57,2,18,1);
    sc_ring(36,181,58,2,19,2,16);
    sc_quad(29,184,33,43,184,33,43,223,14,29,223,14,13);
    for(int a=29;a<=43;a+=14){
        nc_rod(a,185,34,a,223,15,4);
        sc_line(a,187,37,a,223,18,1,16);
    }
    sc_tube(36,222,3,2,9,13,9);
    sc_disk(36,222,13,2,11,2);
    for(int a=30;a<44;a+=4)sc_line(a,215,14,a,229,14,1,15);
    if(wet>14)for(int j=0;j<4;j++){
        int t=(j*9+day.minute)%30;
        sc_line(35+j%3,189+t,35-t/2,34+j%3,193+t,33-t/2,1,16);
    }
}
static void ir_ledge(void){
    /* Fir slats, a raised lip and a folded sleeping pad. */
    for(int y=78;y<=142;y+=64){
        nc_post(291,y,0,73,4);
        nc_rod(292,y,26,259,y,67,5);
        sc_box(256,y-2,66,300,y+2,70,11);
    }
    for(int i=0;i<5;i++)sc_box(256+i*8,69,71,263+i*8,150,75,13-i%3);
    sc_box(296,69,69,300,150,85,10);
    sc_box(262,86,76,291,138,80,5);
    sc_tube(261,135,81,0,31,5,13);
    for(int y=88;y<134;y+=6)sc_line(264,y,81,290,y,81,1,14);
    for(int i=0;i<3;i++)sc_box(256,133+12*i,55-14*i,283,145+12*i,59-14*i,14);
    for(int j=0;j<=1;j++)nc_rod(260+j*19,139,56,260+j*19,171,2,4);
}
static void ir_bell(void){
    /* One-bit equivalent of the red cotton. Contrasting spun threads. */
    for(int i=0;i<32;i++){
        int x=20+3*i,y=213+3*i,z=139-i*(32-i)/10;
        int z2=139-(i+1)*(31-i)/10;
        sc_line(x,y,z,x+3,y+3,z2,4,1);
        sc_line(x,y,z,x+3,y+3,z2,1,i%3?16:6);
    }
    for(int j=0;j<2;j++){
        int x=20+j*96,y=213+j*96;
        nc_post(x,y,0,137,2);sc_ring(x,y,139,1,4,2,14);
    }
    nc_rod(68,261,114,68,261,100,3);
    sc_ring(68,261,99,1,4,2,16);
    nc_flare(68,261,87,10,5,8,12);nc_flare(68,261,76,16,10,11,13);
    sc_tube(68,261,74,2,4,16,15);
    sc_ring(68,261,74,2,16,2,0);sc_tube(68,261,68,2,6,4,15);
}
static void ir_bulkhead(int state){
    /* Room 7's aperture occupies x 117..203, with faces at y 124/137.
       Only the aperture is fastened, never a traversable wall gate. */
    if(!state)return;
    for(int i=-1;i<=1;i+=2){
        int y=130+i*15;
        if(state==1){
            sc_tube(112,130+10*i,65,1,i*9,3,12);
            sc_ring(112,130+i*20,58,1,7,3,0);
            sc_ring(112,130+i*21,58,1,7,1,16);
            continue;
        }
        for(int j=-1;j<=1;j+=2){
            int a=160-45*j,b=160+45*j,v=y+4*j*i;
            sc_quad(a-5,v,15,a+5,v,15,b+5,v,122,b-5,v,122,j<0?12:15);
            for(int t=-5;t<=5;t+=5)sc_line(a+t,v,15,b+t,v,122,1,t?0:5);
            for(int k=0;k<2;k++){
                int x=k?b-4*j:a+4*j,z=k?117:20;
                sc_disk(x,v+i,z,1,3,1);sc_disk(x,v+2*i,z,1,1,16);
            }
        }
    }
}
static void inner_room(int r){
    const int damp=readout(390,r),scar=readout(391,r),warp=readout(392,r),lux=readout(395,r);
    if(lux>=0){
        room_lux=lux;
        sc_disk(208,45,74,2,9,2+lux/7);
        sc_ring(208,45,71,2,8,1,lux>40?16:8);
    }
    for(int j=0;j<2;j++){
        int w=(angle+2+j)&3,t=64+96*roll(1002+500*w,3);
        /* Marks climb out of the soaked plinth. Drying leaves scratches. */
        for(int i=0;i<damp/3;i++){
            int x=23+roll(9842+w*351+i,274),v=7+roll(x,damp/3+1);
            rib(x,15,2,x,15,v,2,1);
            rib(x+1,16,4,x+1,16,v-1,1,8);
        }
        for(int i=0;i<scar/3;i++){
            int x=36+roll(13242+w*193+i,236),h=roll(i+32,24);
            rib(x,19,h+6,x+7,19,h+9,2,0);
            rib(x,19,h+7,x+7,19,h+10,1,12);
        }
        if(warp>5&&(survey_wall&(1<<w)))for(int side=-1;side<=1;side+=2){
            int x=t+side*35;
            for(int k=0;k<4;k++){
                int a=warp*k*(4-k)/48,b=warp*(k+1)*(3-k)/48;
                rib(x-side*a,18,8+16*k,x-side*b,18,24+16*k,3,0);
                rib(x-side*a,19,8+16*k,x-side*b,19,24+16*k,1,10);
            }
        }
    }
    if(r==readout(363,0))ir_worktable(readout(362,0));
    if(r==readout(412,0))ir_diverter(damp);
    if(r==readout(413,0))ir_ledge();
    if(r==readout(414,0))ir_bell();
    if(r==7)ir_bulkhead(readout(372,0));
}
