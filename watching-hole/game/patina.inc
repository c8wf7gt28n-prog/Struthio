/* Living Engravings. Every scar is attached to a surface, in the same
 * coordinates as its cause. No frame counter or private history. */

/* Two ways to read the travelling step. The runners leave their long
 * scores in step(). Lifting it off its first berth also exposes a patch
 * of clean boards and four dark sockets. Leave the joints showing. */
static void step_print(void){
    for(int j=-10;j<=10;j+=2){
        int left=31+roll(4450+j,4),right=71-roll(4480+j,4);
        sc_line(left,249+j,0,right,249+j,0,1,13+roll(4510+j,4));
    }
    for(int i=-1;i<=1;i+=2)for(int j=-1;j<=1;j+=2){
        int x=51+i*17,y=249+j*11;
        sc_quad(x-3,y-3,1,x+3,y-3,1,x+3,y+3,1,x-3,y+3,1,2);
        sc_line(x-3,y+3,1,x+3,y+3,1,1,16);
        sc_line(x+3,y-3,1,x+3,y+3,1,1,13);
    }
}

/* Cross-section of the fixed service light in standard(). The flared
 * foot ends at 7, then bare pipe up to the square collar at 20. A salt
 * ledge follows the recorded peak around these changes of profile. */
static void lamp_strand(int peak,int wet){
    if(peak<2||peak<=wet)return;
    const int cx=244,cy=45;
    int drop=peak-wet;
    if(peak<20){
        int radius=peak<=7?18:7;
        for(int a=0;a<256;a+=16){
            int b=a+9+roll(8130+a,8);
            int x=cx+cosine(a,radius),y=cy+sine(a,radius);
            int u=cx+cosine(b,radius),v=cy+sine(b,radius);
            sc_line(x,y,peak-1,u,v,peak-1,1,1);
            sc_line(x,y,peak,u,v,peak,1,15);
        }
    }else{
        /* The collar projects thirteen units from the lamp axis.
         * Rotate its faces around the post just as survey_staff does. */
        int dx=cx-160,dy=cy-160,h=160-14;
        for(int w=0;w<4;w++){
            int n=8220+w*31;
            for(int i=-13;i<12;i+=5){
                int end=lo(13,i+3+roll(n+i,3));
                int x=dx+wx(w,160+i,h),y=dy+wy(w,160+i,h);
                int u=dx+wx(w,160+end,h),v=dy+wy(w,160+end,h);
                int low=hi(20,peak-lo(drop,1+roll(n+i+1,7)));
                sc_line(x,y,low,x,y,peak,1,8);
                sc_line(x,y,peak-1,u,v,peak-1,1,0);
                sc_line(x,y,peak,u,v,peak,1,15);
            }
        }
    }
    /* A broken skirt of sediment is visible only after the foot clears.
     * Stronger recessions expose more of the same rooted deposits. */
    if(wet)return;
    int n=lo(12,2+drop/2),start=roll(8413,256);
    for(int i=0;i<n;i++){
        int a=i*97+start,radius=19+roll(8414+i,5);
        int x=cx+cosine(a,radius),y=cy+sine(a,radius);
        int u=cx+cosine(a+12,radius),v=cy+sine(a+12,radius);
        sc_line(x,y,1,u,v,1,2,2);
        sc_line(x,y,2,u,v,2,1,14);
    }
}

/* A folded cot opens along X. Four paired cuts end at the feet of the
 * two trestles. The rubbing fades from fresh wood to the underlying cut. */
static void trestle_print(int age_min){
    for(int i=-1;i<=1;i+=2)for(int j=-1;j<=1;j+=2){
        int x=114+i*31,y=268+j*18;
        for(int k=-1;k<=1;k+=2){
            int end=x-i*(15+roll(4861+x+j+k,8));
            sc_line(x,y+3*k,1,end,y+3*k,1,1,1);
            sc_line(x,y+2*k,1,end,y+2*k,1,1,age_min<1440?16:10);
        }
    }
}

/* The eastern brace is laid out across its two shoes. One diagonal
 * stroke per installed plank. The lap bolt leaves a centre punch.
 * Match the exact door exclusion and joints in rounds_brace(). */
static void brace_print(int stage,int fresh){
    int mid=(survey_wall&2)&&roll(1502,3)==0?216:80;
    int chalk=fresh?16:10;
    for(int j=-1;j<=1;j+=2){
        int y=mid+j*35;
        sc_line(258,y,1,279,y,1,1,chalk);
        sc_line(269,y-4,1,269,y+4,1,1,chalk);
        if(stage==1||(j>0&&stage<3))continue;
        sc_line(261,y,1,277,mid-j*35,1,1,3);
        sc_line(262,y,1,278,mid-j*35,1,1,chalk);
    }
    if(stage==3){
        sc_disk(269,mid,2,2,3,0);
        sc_ring(269,mid,3,2,3,1,chalk);
    }
}

/* Drips under the four hems join into uneven dark patches. The floor
 * dries inwards, at the room's actual laundry rate. Use the suspension
 * points rather than the changing positions of the swinging hems. */
static void line_print(int age_min,int left){
    static const int centre[4]={66,122,161,180};
    int spread=hi(1,lo(10,(10*left)/(age_min+left)));
    for(int k=0;k<4;k++){
        int x=centre[k],r=(k<2?5:3)+spread/2;
        for(int b=-r;b<=r;b++){
            int y=75+b;
            int span=(r*r-b*b)/r+roll(6920+30*k+b,3);
            sc_line(x-span,y,1,x+span,y,1,1,8-spread/2);
            if(b>r/3&&b%3==0)sc_line(x-span,y,2,x,y,2,1,13);
        }
    }
}

static void patina(int r){
    if(r<512&&travel)step_print();
    if(survey_mm<0)return;
    int wet=(survey_mm+10)/20;
    lamp_strand((readout(242,r)+10)/20,wet);
    if(wet||!readout(280,0))return;
    /* Only the most recent completed job is dated. Earlier cuts
     * keep a neutral edge when another task takes over the clock. */
    int fitted=readout(308,r),last=readout(302,r),age_min=readout(330,r);
    int progress=readout(284,0)==r?readout(333,0):0;
    int job=progress?readout(285,0):0;
    if((fitted&2)||(job==2&&progress>=2))
        trestle_print(job==2?0:last==2?age_min:1440);
    if((fitted&8)||job==4)
        brace_print((fitted&8)?3:progress,job==4||(last==4&&age_min<1440));
    if((fitted&1)&&last==1&&age_min>=0){
        int left=readout(332,r);
        if(left>0)line_print(age_min,left);
    }
}
