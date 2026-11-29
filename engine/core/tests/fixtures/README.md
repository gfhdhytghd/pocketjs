# Continuous contour references

The JSON captures public SwiftUI `Shape.path(in:)` cubic control points on macOS 27.0 (26A428), 2026-11-29. The 132 x 44, radius 22 `RoundedRectangle` path was checked against `Capsule(style:.continuous)` and is identical on that runtime.

`../generate_continuous_reference.py` generates 240 boundary points over eight aspect/radius cases and binary clip references for 174,240 pixel centres at densities 1 through 4. The raster oracle intersects an independently sampled double-precision polyline (10,000 samples per native cubic). Four centres within 0.002 logical pixels of the native boundary are excluded from the binary classification assertion. Native `Path.contains` uses a distinct containment implementation; these fixtures explicitly validate the materialized cubic contour that is rendered.

Run `python3 engine/core/tests/generate_continuous_reference.py` from PocketJS. A containing PodJS checkout can additionally pass `--cpp-header tests/cpp/continuous_corner_reference.h` to generate its matching C++ fixtures.

This calibrates geometric contours for the recorded runtime. It does not promise identical antialiasing, all Apple OS versions, or mathematical curvature continuity across every cubic approximation join.
