// Capture the independent native AA oracle on macOS, outside the Rust tests.
// xcrun swift capture_continuous_aa.swift /path/to/continuous_aa_reference.bin
import SwiftUI
import CoreGraphics
import Foundation
let width=264,height=88
let context=CGContext(data:nil,width:width,height:height,bitsPerComponent:8,
    bytesPerRow:width*4,space:CGColorSpace(name:CGColorSpace.sRGB)!,
    bitmapInfo:CGImageAlphaInfo.premultipliedLast.rawValue)!
context.setAllowsAntialiasing(true);context.setShouldAntialias(true)
context.translateBy(x:0,y:CGFloat(height));context.scaleBy(x:2,y:-2)
context.setFillColor(red:1,green:1,blue:1,alpha:1)
context.addPath(Capsule(style:.continuous).path(in:CGRect(x:0,y:0,width:132,height:44)).cgPath)
context.fillPath()
let pixels=context.data!.assumingMemoryBound(to:UInt8.self)
let alpha=(0..<(width*height)).map {pixels[$0*4+3]}
try Data(alpha).write(to:URL(fileURLWithPath:CommandLine.arguments[1]))
