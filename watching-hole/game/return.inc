/* Life at the bottom of the aperture. Derive each return from the
 * selected journal state and the printed page, including in recall. */
static void silk(uint8_t *p,int x,int y,int a,int b,int w){
    kas_line_thick(p,x,y,a,b,w+3,KAS_INK);
    kas_line_thick(p,x,y,a,b,w,KAS_PAPER);
}

/* The leading wing is pale, the smaller lower wing scalloped. Rotate
 * in integer space around the thorax to vary the angle of approach. */
static void visitor_moth(uint8_t *p,int x,int y,int angle,int scale){
    int c=kas_icos(angle)*scale,s=kas_isin(angle)*scale;
    static const int8_t wing[][2]={
        {0,0},{4,-5},{18,-11},{25,-12},{24,-5},{21,1},{16,2},
        {17,5},{15,8},{12,8},{10,10},{6,9},{3,6}
    };
    for(int d=-1;d<=1;d+=2){
#define TX(i,j) (x+((i)*d*c-(j)*s)/10240)
#define TY(i,j) (y+((i)*d*s+(j)*c)/10240)
        kas_pt v[13];
        for(int i=0;i<13;i++){
            v[i].x=TX(wing[i][0],wing[i][1]);
            v[i].y=TY(wing[i][0],wing[i][1]);
        }
        for(int i=0;i<13;i++)kas_line_thick(p,v[i].x,v[i].y,v[(i+1)%13].x,v[(i+1)%13].y,5,1);
        kas_poly_fill(p,v,13,0);
        kas_line(p,TX(4,1),TY(4,1),TX(16,2),TY(16,2),1);
        kas_line(p,TX(10,-7),TY(10,-7),TX(16,1),TY(16,1),1);
        kas_disc(p,TX(18,-5),TY(18,-5),scale/4,1);
        kas_disc(p,TX(10,5),TY(10,5),1,1);
        silk(p,TX(1,-3),TY(1,-3),TX(5,-11),TY(5,-11),1);
    }
    kas_line_taper(p,x,y,x-11*s/10240,y+11*c/10240,7,4,1);
    kas_line_taper(p,x,y,x-11*s/10240,y+11*c/10240,3,1,0);
    kas_disc(p,x+2*s/10240,y-2*c/10240,4,1);
    kas_disc(p,x+2*s/10240,y-2*c/10240,2,0);
#undef TX
#undef TY
}

static void unfurl(uint8_t *p,int x,int dir,int n){
    int a=x,b=480;
    for(int i=1;i<=n;i++){
        int end=x+dir*(i*i/2-i*2),y=480-10*i;
        silk(p,a,b,end,y,2);
        if(i>1){
            for(int d=-1;d<=1;d+=2){
                int span=19-i,dx=d*dir*span,dy=8+d*i;
                int u=end+dx,v=y-dy;
                kas_line_taper(p,end,y,u,v,8,3,1);
                kas_line_taper(p,end,y,u,v,5,1,0);
                kas_line(p,end,y,end+dx*2/3,y-dy*2/3,1);
            }
        }
        a=end;b=y;
    }
    silk(p,a,b,a+dir*6,b-7,2);
    kas_disc(p,a+dir*10,b-6,7,1);
    kas_arc(p,a+dir*10,b-6,5,dir>0?-102:24,dir>0?132:249,2,0);
    kas_disc(p,a+dir*10,b-6,1,0);
}

static void cobweb(uint8_t *p,int edge,int dir,int age){
    /* A corner of a web with an off-centre hub. A hanging thread
     * bends toward the centre in between two taut spokes. */
    int x=edge+dir*3,y=476;
    static const int ux[6]={0,31,56,81,94,96},uy[6]={97,89,76,55,28,0};
    for(int i=0;i<6;i++)
        silk(p,x,y,x+dir*ux[i],y-uy[i],1+(i==2||i==4));
    for(int j=0;j<age+1;j++)for(int i=1;i<6;i++){
        int r=15+17*j;
        int a=x+dir*r*ux[i-1]/100,b=y-r*uy[i-1]/100;
        int u=x+dir*r*ux[i]/100,v=y-r*uy[i]/100;
        int m=(a+u)/2-dir*(1+j/2),n=(b+v)/2+j+1;
        int l=(m+a)/2-dir*(j>1),k=(m+u)/2-dir*(j>1);
        silk(p,a,b,l,(b+n)/2+1,1);silk(p,l,(b+n)/2+1,m,n,1);
        silk(p,m,n,k,(n+v)/2+1,1);silk(p,k,(n+v)/2+1,u,v,1);
    }
    if(age>=3){
        int u=x+dir*37,v=y-45;
        silk(p,u,v,u,v-24,1);
        for(int d=-1;d<=1;d+=2)for(int k=-1;k<=1;k++)
            silk(p,u,v,u+10*d,v+7*k,1);
        kas_disc(p,u,v-2,7,1);kas_disc(p,u,v-2,5,0);
        kas_disc(p,u,v-3,3,1);
    }
}

static void votive(uint8_t *p,int x,int dir,int age){
    int y=405+12*age;
    kas_rect_fill(p,x-17,y,x+17,479,1);
    kas_ellipse_fill(p,x,y,17,8,1);
    kas_rect_fill(p,x-14,y,x+14,479,0);
    kas_rect_fill(p,x+1,y,x+13,479,1);
    kas_rect_fill(p,x-4,y+2,x+3,479,KAS_PAT(KAS_PAT_GREY,24));
    kas_ellipse_fill(p,x,y,15,6,0);
    kas_ellipse_fill(p,x,y,11,3,1);
    for(int j=0;j<3;j++){
        int a=x+2+4*j,b=y+6+(j==1?4+2*age:1);
        kas_line_taper(p,a,y+5,a,b,3,2,0);
        kas_disc(p,a,b,2,0);
    }
    kas_line(p,x-9,y+13,x-9,478,1);
    kas_line_dash(p,x-7,y+10,x-7,478,6,5,1);
    silk(p,x,y,x-2,y-10,2);
    if(age<4){
        int a=x+dir*(age==2?-6:5);
        kas_line_taper(p,x,y-16,a,y-37,18,4,1);
        kas_line_taper(p,x,y-16,a,y-37,12,1,0);
        kas_line_taper(p,x-1,y-12,x-1,y-23,5,1,1);
        for(int i=0;i<7;i++){
            int t=i*19+6;
            int c=kas_icos(t),s=kas_isin(t);
            kas_line(p,x+17*c/1024,y-19-22*s/1024,x+22*c/1024,y-19-29*s/1024,0);
        }
    }else{
        int a=x-2;
        for(int i=1;i<27;i++){
            int b=x-2+dir*kas_isin(i*9)*i/2450;
            kas_line(p,a,y-8-i*2,b,y-10-i*2,0);a=b;
        }
    }
}

static void traces(uint8_t *page,int r,int v,int visits,int passage,int marks){
    if(visits<=0||v||r<16||r>=2048)return;
    if(r>=512 && ((r-512)%32==0 || night_stamp(r)))return;
    /* Keep a busy, pale corner completely untouched. Take the quieter
     * corner when the address alone cannot decide between the two. */
    int dark[2]={0,0};
    for(int i=0;i<2;i++){
        for(int y=376;y<480;y+=4)for(int u=2;u<106;u+=4)
            dark[i]+=kas_px_get(page,i?799-u:u,y);
    }
    int diff=dark[1]-dark[0];
    unsigned seed=kas_hash2(r,49);
    int side=diff>34?1:diff<-34?0:(int)(seed&1);
    if(dark[side]<455)return;
    int edge=side?799:0,dir=side?-1:1;
    int x=edge+dir*(38+(int)((seed>>5)%23));
    int age=visits+(passage>2?2:passage);
    if(age>4)age=4;
    switch((seed>>1)&3u){
    case 0:
        visitor_moth(page,x,447-dir*3,dir*((int)((seed>>10)%28)+4),10);
        if(age>=2)visitor_moth(page,x+dir*21,407,-dir*25,7);
        if(age>=3)visitor_moth(page,x-dir*20,411,dir*16,6);
        if(age>=4)visitor_moth(page,x+dir*32,467,-dir*12,5);
        break;
    case 1:
        unfurl(page,x,dir,3+age+(age>2));
        if(age>=3)unfurl(page,x-dir*9,-dir,age+1);
        break;
    case 2:cobweb(page,edge,dir,age);break;
    default:votive(page,x,dir,age);break;
    }
    /* Chalk dust falls into the same shallow recess on each return. */
    if(marks&CHALK)for(int j=0;j<11;j++){
        int u=edge+dir*(int)(kas_hash2(r,6*j+127)%90u+6u);
        int y=472+(int)(kas_hash2(r,6*j+137)%8u);
        kas_hspan(page,u,u+(j%4),y,0);
    }
}
