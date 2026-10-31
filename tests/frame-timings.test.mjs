import assert from 'node:assert/strict';
import {FrameTimings} from '../dist/frame-timings.mjs';
const f=new FrameTimings(120);
for(let i=0;i<120;i++)f.record(1000/60);
assert.equal(f.summary().averageFps,60);
f.record(1500);const stalled=f.summary();assert.equal(stalled.windowSamples,120);assert.equal(stalled.renderSamples,121);assert.equal(stalled.frameMs.max,1500);assert.equal(stalled.framesOver50ms,1);assert(stalled.averageFps<40,'Do not discard visible stalls to inflate FPS');
f.record(NaN);f.record(-1);assert.equal(f.summary().renderSamples,121);
f.reset();assert.equal(f.summary().windowSamples,0);assert.equal(f.summary().averageFps,null);
console.log('Frame timings: stable cadence, bounded window, long stalls, invalid samples and new-run reset pass');
