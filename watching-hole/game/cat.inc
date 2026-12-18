/* The night cat. The same placement and depth convention as Kas's hair
 * and sleeves. Ink the silhouette on a small transparent scratch plate
 * before lettering in the whiskers. Nothing here survives a draw. */
typedef struct { uint8_t fur[52][85]; } CatInk;
enum { CAT_BLACK=1, CAT_WHITE=2, CAT_GREY=3 };

static void cat_dot(CatInk *c,int x,int h,int v){
    if((unsigned)(x+42)<85&&(unsigned)(h+3)<52)c->fur[h+3][x+42]=(uint8_t)v;
}
static void cat_oval(CatInk *c,int x,int h,int rx,int ry,int v){
    int a=rx*rx,b=ry*ry;
    for(int j=-ry;j<=ry;j++)for(int i=-rx;i<=rx;i++)
        if(i*i*b+j*j*a<=a*b+(a+b)/3)cat_dot(c,x+i,h+j,v);
}
static void cat_stroke(CatInk *c,int x,int h,int X,int H,int r,int v){
    int k=hi(1,hi(pos(X-x),pos(H-h)));
    for(int i=0;i<=k;i++){
        int u=x+((X-x)*i+50*k+k/2)/k-50;
        int j=h+((H-h)*i+50*k+k/2)/k-50;
        if(r)cat_oval(c,u,j,r,r,v);
        else cat_dot(c,u,j,v);
    }
}
/* Fur at this size is mostly the white of the page. Break the rim at
 * the ends of the stiff hairs and put one or two hooks in the undercoat. */
static void cat_head(CatInk *c,int x,int top,int pose,int turn){
    static const char *const watch[]={
        " #              # ",
        " ##            ## ",
        " #+#         ##+# ",
        " #+####  #####+#  ",
        " #++#########++#  ",
        "  #######.#####   ",
        "  ##+####.##+###  ",
        "  #...###.#...##  ",
        " ##.#..#..#.#..#  ",
        " ##...##...#..### ",
        "  ####..###..###  ",
        "   ##....#....##  ",
        "    #...#.#...#   ",
        "     #.......#    ",
        "       #####      "
    };
    static const char *const profile[]={
        "  #          #    ",
        "  ###       ##    ",
        "  #+##    ##+#    ",
        "  #++#######+#    ",
        "  ##+#########    ",
        "  ##########.##   ",
        "  ######+###.###  ",
        " ######...##..##  ",
        "  #####.#..#...## ",
        "  #####...#....## ",
        "   ######....###  ",
        "    ###.......#   ",
        "    ###.....##    ",
        "      #....#      ",
        "       ####       "
    };
    static const char *const sleeping[]={
        "  #            #  ",
        "  ##          ##  ",
        "  ###        ##   ",
        "  #+#########+#   ",
        "  ##+#########    ",
        "  #######.#####   ",
        "  #######.######  ",
        "  ##.###..####.#  ",
        "  ###...#..#..##  ",
        "   ###..###..###  ",
        "    ##...#....#   ",
        "     #..#.#..#    ",
        "      #.....#     ",
        "       #####      ",
        "                  "
    };
    static const char *const shelter[]={
        "                  ",
        "                  ",
        "                  ",
        "      ######      ",
        "##################",
        " #++#####.####++# ",
        "  #+#####.####+#  ",
        "  ##...##.#...##  ",
        "  ##.#.#..#.#.##  ",
        "  ##...#...#..##  ",
        "  ####..###..###  ",
        "   ##....#....##  ",
        "    #...#.#...#   ",
        "     #.......#    ",
        "       #####      "
    };
    const char *const *mask=pose==1?sleeping:pose==2?shelter:turn?profile:watch;
    for(int j=0;j<15;j++)for(int i=0;i<18;i++){
        char p=mask[j][i];
        if(p!=' ')cat_dot(c,x+i-9,top-j,p=='#'?CAT_BLACK:p=='.'?CAT_WHITE:CAT_GREY);
    }
    int h=top-(pose==1?10:11);
    for(int k=-1;k<=1;k+=2){
        int u=x+(turn?4:0)+k*4,l=pose==1?6:8;
        cat_stroke(c,u,h+1,u+k*l,h+2,0,CAT_WHITE);
        cat_stroke(c,u+k,h,u+k*(l+1),h-1,0,CAT_WHITE);
        cat_stroke(c,u+k,h-1,u+k*(l-1),h-3,0,CAT_WHITE);
        cat_dot(c,u,h,CAT_BLACK);
    }
}
/* From the hock to the bent wrist and the white socks. The farther
 * pair touch down two pixels above the others, on the far side. */
static void cat_leg(CatInk *c,int x,int h,int knee,int bend,int paw,int behind){
    int y=behind?3:1;
    cat_stroke(c,x,h,knee,bend,2,CAT_BLACK);
    cat_stroke(c,knee,bend,paw,y+1,1,CAT_BLACK);
    cat_stroke(c,paw,y,paw+2,y,1,CAT_BLACK);
    cat_stroke(c,paw,y+3,paw,y,1,behind?CAT_GREY:CAT_WHITE);
    cat_oval(c,paw+1,y,2,1,CAT_WHITE);
    cat_dot(c,paw+2,y-1,CAT_BLACK);
}
/* Successive lengths of a tail. Always taper to a small white hook.
 * Its free end changes with the same quarter hour as the gait. */
static void cat_tail(CatInk *c,int x,int h,int pose,int phase){
    int a=x,b=h,lean=sine(phase,3);
    int high=pose==3?5:pose==4?9:0;
    for(int j=1;j<=22;j++){
        int u,v;
        if(j<=8){
            u=x-j;v=h+j*j/13;
        }else{
            u=x-8-(j-8)*(j-8)/48+lean*(j-8)/14;
            v=h+5+(j-8)*(15+high)/14;
        }
        if(j>=16){
            int t=(j-16)*23;
            int k=x-9+lean*8/14;
            u=k-4+cosine(t,4);
            v=h+5+8*(15+high)/14+sine(t,4);
        }
        cat_stroke(c,a,b,u,v,j<14?2:1,j>=20?CAT_WHITE:CAT_BLACK);
        if(j==4||j==5||j==12)cat_dot(c,u-1,v+1,CAT_WHITE);
        a=u;b=v;
    }
}
static void cat_roam(CatInk *c,int pose,int phase,int front){
    int stride=phase%256<128?2+sine(phase,4):-2+sine(phase,4);
    int rise=pose==4?3:0;
    int head=31+rise+cosine(phase*2,1);
    cat_tail(c,-12,16,pose,phase);
    cat_leg(c,-10,13,-13-stride/2,8,-11-stride,1);
    cat_leg(c,9,14,9+stride/2,8,10+stride,1);
    cat_oval(c,-1,15,14,6,CAT_BLACK);
    cat_oval(c,-10,15,7,7,CAT_BLACK);
    cat_oval(c,9,16,6,7,CAT_BLACK);
    cat_stroke(c,7,16,12,head-10,5,CAT_BLACK);
    /* White stomach and shirtfront running up under the jaw. */
    cat_stroke(c,-6,10,7,11,1,CAT_WHITE);
    cat_stroke(c,13,head-12,11,12,2,CAT_WHITE);
    cat_stroke(c,9,head-14,11,12,1,CAT_WHITE);
    cat_stroke(c,12,13,13,9,0,CAT_WHITE);
    cat_stroke(c,-12,15,-8,10,3,CAT_BLACK);
    cat_leg(c,-8,10,-13+stride/2,6,-11+stride,0);
    cat_leg(c,8,15,7-stride/3,9,9-stride,0);
    cat_stroke(c,-9,15,-6,12,0,CAT_GREY);
    cat_stroke(c,-6,12,-8,9,0,CAT_WHITE);
    cat_stroke(c,-12,19,-9,20,0,CAT_WHITE);
    cat_stroke(c,-3,19,1,19,0,CAT_GREY);
    cat_stroke(c,6,14,5,10,0,CAT_WHITE);
    cat_head(c,13,head,pose,!front&&pose==0);
}
static void cat_tucked(CatInk *c,int pose,int phase){
    int nap=pose==1;
    cat_oval(c,-4,9,14,8+nap,CAT_BLACK);
    cat_oval(c,-11,8,8,7,CAT_BLACK);
    cat_oval(c,6,8,8,6,CAT_BLACK);
    cat_oval(c,8,5,6,3,CAT_WHITE);
    cat_oval(c,nap?13:16,2,4,2,CAT_BLACK);
    cat_oval(c,nap?13:16,2,3,1,CAT_WHITE);
    cat_stroke(c,-12,14,-8,16,0,CAT_WHITE);
    cat_stroke(c,-8,16,-5,16,0,CAT_GREY);
    cat_stroke(c,-5,12,-2,10,0,CAT_WHITE);
    cat_stroke(c,-2,10,-3,7,0,CAT_GREY);
    cat_head(c,nap?6:12,nap?19:22,pose,0);
    /* Coiled tail lies across the nose in sleep. */
    cat_stroke(c,-15,8,-15,5,3,CAT_BLACK);
    cat_stroke(c,-15,5,-10,3,3,CAT_BLACK);
    cat_stroke(c,-10,3,3,2,2,CAT_BLACK);
    cat_stroke(c,-14,7,-10,5,0,CAT_WHITE);
    cat_stroke(c,-10,5,-1,4,0,CAT_WHITE);
    cat_stroke(c,2,2,8,nap?4:2,1,CAT_WHITE);
    if(!nap){
        int t=sine(phase,2);
        cat_stroke(c,-17,6,-19,9+t,1,CAT_BLACK);
        cat_oval(c,10,1,3,1,CAT_WHITE);
    }
}
static void cat_pounce(CatInk *c,int phase){
    int lift=cosine(phase,2);
    cat_tail(c,-13,18,3,phase);
    cat_leg(c,-11,16,-13,8,-12,1);
    cat_oval(c,-10,16,8,8,CAT_BLACK);
    cat_stroke(c,-7,17,8,10,6,CAT_BLACK);
    cat_stroke(c,-4,11,6,6,1,CAT_WHITE);
    cat_stroke(c,-13,16,-9,11,3,CAT_BLACK);
    cat_leg(c,-9,11,-14,6,-15,0);
    cat_leg(c,6,10,12,7,16,1);
    cat_stroke(c,-12,20,-9,21,0,CAT_WHITE);
    cat_stroke(c,-6,15,-4,12,0,CAT_GREY);
    cat_stroke(c,-4,12,-7,8,0,CAT_WHITE);
    cat_stroke(c,8,13,11,6,3,CAT_WHITE);
    cat_head(c,10,23+lift,3,0);
    cat_stroke(c,4,8,9,3,2,CAT_BLACK);
    cat_stroke(c,9,3,20,4+lift,2,CAT_BLACK);
    cat_stroke(c,14,3,20,4+lift,1,CAT_WHITE);
    cat_oval(c,21,4+lift,2,2,CAT_WHITE);
    cat_dot(c,22,4+lift,CAT_BLACK);
}

/* A line of alternating pads runs in from the actual door, with a turn
 * just inside the sill. Prints in the first film of water go quickly.
 * In deeper water only the perch can be dry. */
static void cat_tracks(int r,int wet){
    int elapsed=readout(304,r),entry=readout(306,r),life=wet?45:180;
    if(elapsed<0||elapsed>=life||!entry||wet>2)return;
    int k=entry==1?0:entry==2?1:entry==4?2:entry==8?3:-1;
    int t=k<0?0:64+roll(1002+500*k,3)*96;
    int count=6-5*elapsed/life;
    for(int i=0;i<count;i++){
        int a=(i&1?3:-3)+(t<160?1:-1)*i*i/2,b=33+10*i;
        int x=k<0?(r<512?68:133)+8*i:wx(k,t+a,b);
        int y=k<0?(r<512?202:143)+a:wy(k,t+a,b);
        int s=hi(0,7*elapsed/life-i/2),z=wet+2;
        int u=k<0||k==3?1:k==1?-1:0,v=k==0?1:k==2?-1:0;
        sc_disk(x,y,z,2,2,s);
        for(int j=-1;j<=1;j++){
            int h=4-pos(j);
            sc_disk(x+h*u+j*v*2,y+h*v-j*u*2,z,2,1,s);
        }
        sc_line(x-1,y,z+1,x,y,z+1,1,15-s);
    }
}

/* Keep the pad of the crate clear of the water. The brass corners,
 * handles and seams are physical details seen from opposite sides. */
static void cat_crate(int x,int y,int h){
    sc_box(x-20,y-13,0,x+20,y+13,h-3,7);
    for(int j=-1;j<=1;j+=2){
        int v=y+14*j;
        sc_line(x-6,v,h-9,x+6,v,h-9,3,0);
        sc_line(x-5,v,h-8,x+5,v,h-8,1,16);
        for(int i=-1;i<=1;i+=2){
            int u=x+i*18;
            sc_box(u-2,v-1,0,u+2,v+1,h-3,12);
            for(int k=6;k<h-4;k+=10)sc_disk(u,v+j,k,1,1,1);
        }
    }
    sc_box(x-21,y-14,h-4,x+21,y+14,h,11);
    for(int j=-7;j<=7;j+=7)sc_line(x-20,y+j,h,x+20,y+j,h,1,5);
}

/* A fine rim of paper around the black coat gives it a readable outline
 * on both iron and tile. Stamp each sample into the normal depth buffer,
 * so it can disappear behind a rail or turn up again in the water. */
static void cat_impression(const CatInk *c,Point p,int sign){
    /* Two slender cuts, dark outside light, survive a bright seam or
     * deep shadow. Keep paws clear of the floor's projected shadow. */
    for(int j=1;j<51;j++)for(int i=1;i<84;i++)if(c->fur[j][i]){
        int h=j-3;
        for(int k=-2;k<=2;k+=4){
            put(p.x+(i-42)*sign+k,p.y-h,p.z+h+20,0);
            put(p.x+(i-42)*sign,p.y-h+k,p.z+h+20-k,0);
        }
    }
    for(int j=1;j<51;j++)for(int i=1;i<84;i++){
        int v=c->fur[j][i];
        if(!v){
            int a=c->fur[j-1][i],b=c->fur[j+1][i],d=c->fur[j][i-1],e=c->fur[j][i+1];
            if(!a&&!b&&!d&&!e)continue;
            v=(a==CAT_BLACK||b==CAT_BLACK||d==CAT_BLACK||e==CAT_BLACK)?CAT_WHITE:CAT_BLACK;
        }
        int h=j-3;
        put(p.x+(i-42)*sign,p.y-h,p.z+h+28,v==CAT_BLACK?0:v==CAT_WHITE?16:7);
    }
}
static void draw_cat(int r){
    int wet=hi(0,(survey_mm+10)/20);
    cat_tracks(r,wet);
    if(readout(283,0)!=r)return;
    int pose=readout(299,0),entry=readout(306,r);
    int phase=readout(3,0)%1440*5+roll(1712,256);
    int bed=(readout(308,r)&2)&&(pose==1||pose==2);
    /* Use one world position for all four bearings. From a low angle
     * the sorting counters and the spare travelling step can hide a
     * whole animal. In the lower rooms there is a high dispatch box. */
    int beside=readout(298,0)==6&&readout(0,0)==r;
    int x=bed?130:beside?222:188,y=bed?279:283,z=bed?44:0;
    if(!bed&&(wet||r>=512||travel==1||beside)){
        z=hi(r>=512?47:beside?31:34,wet+11);
        cat_crate(x,y,z);
    }
    int direction=entry==2?-1:entry==8?1:entry==1?1:entry==4?-1:roll(1713,2)?1:-1;
    int east=angle<2?1:-1,sign=(angle==0||angle==3?-1:1)*direction;
    CatInk c={0};
    if(pose==1||pose==2)cat_tucked(&c,pose,phase);
    else if(pose==3)cat_pounce(&c,phase);
    else cat_roam(&c,pose,phase,direction==east);
    if(pose==3){
        /* A loose loop slips off the ball below the outstretched paw. */
        int u=x+direction*15,v=y;
        sc_tube(u,v,z+1,2,6,4,13);
        sc_ring(u,v,z+4,1,4,1,0);
        sc_line(u-3,v,z+8,u+3,v,z+8,1,0);
        sc_line(u,v,z+1,u+3*direction,v+5,z+1,1,16);
        sc_ring(u+4*direction,v+7,z+1,2,3,1,16);
    }
    sc_disk(x,y,z+1,2,11,2);
    pen=1;
    cat_impression(&c,pr(x,y,z+1),sign);
}
