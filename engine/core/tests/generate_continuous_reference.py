#!/usr/bin/env python3
"""Regenerate test fixtures from captured native SwiftUI cubic control points."""
from pathlib import Path
import argparse, bisect, json
core=Path(__file__).resolve().parents[1]
parser=argparse.ArgumentParser();parser.add_argument('--cpp-header',type=Path);args=parser.parse_args()
families=json.loads((core/'tests/fixtures/swiftui-continuous-paths.json').read_text())['families']
rows=[];capsule=[]
for f in families:
 path=f['path'];idx=next(i for i,e in enumerate(path) if e['op']=='line' and e.get('p',[0,1])[1]==0);point=path[idx]['p'];poly=[point]
 for seg in path[idx+1:idx+4]:
  a=seg['p'];x0,y0=point;x1,y1,x2,y2,x3,y3=a
  def at(t):
   u=1-t;return (u**3*x0+3*u*u*t*x1+3*u*t*t*x2+t**3*x3,u**3*y0+3*u*u*t*y1+3*u*t*t*y2+t**3*y3)
  for i in range(10):rows.append((f['w'],f['h'],f['r'],*at((i+.5)/10)))
  poly.extend(at(i/10000) for i in range(1,10001));point=[x3,y3]
 if (f['w'],f['h'],f['r'])==(132,44,22):capsule=poly
comment='// Generated from macOS SwiftUI Shape.path native output; see tests/fixtures.\n'
rust=comment+'const CONTINUOUS_REFERENCE: &[(f32,f32,f32,f32,f32)] = &[\n'+''.join('    ('+','.join(f'{v:.10f}' for v in r)+'),\n' for r in rows)+'];\n'
(core/'src/continuous_reference.rs').write_text(rust)
if args.cpp_header:
 cpp=comment+'#pragma once\nstruct ContinuousReference {float w,h,r,x,y;};\nstatic constexpr ContinuousReference continuousReference[] = {\n'+''.join('  {'+','.join(f'{v:.10f}f' for v in r)+'},\n' for r in rows)+'};\n'
 args.cpp_header.write_text(cpp)
xs=[p[0] for p in capsule]
def boundary(x):
 if x<=xs[0]:return 0.0
 k=bisect.bisect_left(xs,x)
 if k>=len(xs):return capsule[-1][1]
 x0,y0=capsule[k-1];x1,y1=capsule[k];return y0+(y1-y0)*(x-x0)/(x1-x0)
mask=bytearray();near=bytearray();bit=skipped=0
for density in range(1,5):
 for y in range(44*density):
  for x in range(132*density):
   if bit%8==0:mask.append(0);near.append(0)
   px=(x+.5)/density;py=(y+.5)/density;dy=min(py,44-py);edge=boundary(max(px,132-px))
   if dy>=edge:mask[bit//8]|=1<<(bit%8)
   if abs(dy-edge)<.002:near[bit//8]|=1<<(bit%8);skipped+=1
   bit+=1
(core/'src/continuous_clip_reference.bin').write_bytes(mask)
(core/'src/continuous_clip_boundary.bin').write_bytes(near)
print(f'{len(rows)} boundary points; {bit} pixel centres; {skipped} subpixel boundary exclusions')
