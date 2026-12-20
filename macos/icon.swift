import AppKit

// macOS packaging helper. All points are in the shared 24-unit Drawt mark.
let dir = URL(fileURLWithPath:CommandLine.arguments[1])
for base in [16,32,128,256,512] {
    for factor in [1,2] {
        let n = base * factor
        let bitmap = NSBitmapImageRep(bitmapDataPlanes:nil, pixelsWide:n,pixelsHigh:n,bitsPerSample:8,samplesPerPixel:4,hasAlpha:true,isPlanar:false,colorSpaceName:.deviceRGB,bytesPerRow:0,bitsPerPixel:0)!
        let graphics = NSGraphicsContext(bitmapImageRep:bitmap)!
        NSGraphicsContext.current = graphics
        let ctx = graphics.cgContext
        ctx.translateBy(x:0,y:CGFloat(n))
        ctx.scaleBy(x:CGFloat(n)/24,y:CGFloat(n)/(-24))
        NSColor(srgbRed:0.25,green:0.35,blue:0.87,alpha:1).setFill()
        NSBezierPath(roundedRect:NSRect(x:2,y:2,width:20,height:20),xRadius:4.6,yRadius:4.6).fill()
        ctx.translateBy(x:2.5,y:2.7)
        ctx.scaleBy(x:0.79,y:0.79)
        let mark = NSBezierPath()
        mark.move(to:NSPoint(x:18,y:4))
        mark.line(to:NSPoint(x:10,y:17))
        mark.curve(to:NSPoint(x:6,y:12),controlPoint1:NSPoint(x:6,y:23),controlPoint2:NSPoint(x:1,y:17))
        mark.curve(to:NSPoint(x:13,y:12),controlPoint1:NSPoint(x:8.67,y:9.33),controlPoint2:NSPoint(x:11,y:9.33))
        mark.curve(to:NSPoint(x:21,y:14),controlPoint1:NSPoint(x:15,y:15),controlPoint2:NSPoint(x:11,y:23))
        mark.lineWidth=3.2
        mark.lineCapStyle = .round
        mark.lineJoinStyle = .round
        NSColor.white.setStroke()
        mark.stroke()
        NSGraphicsContext.current=nil
        let suffix = factor==1 ? "" : "@2x"
        try bitmap.representation(using:.png,properties:[:])!.write(to:dir.appendingPathComponent("icon_\(base)x\(base)\(suffix).png"))
    }
}
