// STRUTHIO ARCADE · the flight recorder behind LAST FLIGHT. The sim is
// deterministic, so half a minute of play is one state and its input frames:
// the replay is the real game stepping again, and a flap can take it over at
// any tick. It keeps whole 10 s segments, the last 30-40 s. Pure: no DOM.
export const SEGMENT_TICKS=600,KEEP_SEGMENTS=4;
const BIG=new Set(['JOUST_WIN','PLAYER_DEATH']);
export class FlightRecorder{
constructor(){this.clear();}
clear(){this.segments=[];}
// Before each tick: the state it starts from and the frame it is given.
push(state,frame){
let seg=this.segments[this.segments.length-1];
if (!seg||seg.frames.length>=SEGMENT_TICKS){
seg={start:structuredClone(state),frames:[],marks:[]};
this.segments.push(seg);
if (this.segments.length>KEEP_SEGMENTS) this.segments.shift();
}
seg.frames.push({...frame});
}
// After the tick: remember the big moments, for the replay's slow motion.
note(events){
const seg=this.segments[this.segments.length-1];
if (seg&&events.some((e)=>BIG.has(e.type)||(e.type==='RING'&&e.gold))) seg.marks.push(seg.frames.length-1);
}
flight(){
if (!this.segments.length) return null;
const frames=[],marks=[];
for (const seg of this.segments){marks.push(...seg.marks.map((m)=>m+frames.length));frames.push(...seg.frames);}
return{start:this.segments[0].start,frames,marks};
}
// The player took over at tick `at` of a replay: what was flown so far is the new recording.
branch(flight,at){
this.segments=at>0?[{start:structuredClone(flight.start),frames:flight.frames.slice(0,at),marks:flight.marks.filter((m)=>m<at)}]:[];
}
}
// Replay speed at tick i: eases down to a third as a big moment comes and back after it.
const LEAD=20,TAIL=16,SLOW=.34;
export function replaySpeed(marks,i){
let speed=1;
for (const m of marks){
const d=m-i;
if (d>LEAD||d<-TAIL) continue;
const k=d>=0?1-d/LEAD:1+d/TAIL,ease=Math.min(1,k*2.2);
speed=Math.min(speed,1-(1-SLOW)*ease);
}
return speed;
}
