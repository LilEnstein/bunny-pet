// Real mouse events on the pet of `--demo`, a picture after each. Finds the pet by its window.
import AppKit
func pets() -> [CGRect] {
    let all = CGWindowListCopyWindowInfo(.optionOnScreenOnly, kCGNullWindowID) as! [[String: Any]]
    return all.filter { ($0["kCGWindowOwnerName"] as? String ?? "").hasPrefix("B") && ($0["kCGWindowLayer"] as? Int) == 25 }
        .compactMap { CGRect(dictionaryRepresentation: $0["kCGWindowBounds"] as! CFDictionary) }
        .filter { abs($0.width / $0.height - 39.0 / 36.0) < 0.02 }
}
func post(_ t: CGEventType, _ p: CGPoint, _ b: CGMouseButton = .left, clicks: Int64 = 1) {
    let e = CGEvent(mouseEventSource: nil, mouseType: t, mouseCursorPosition: p, mouseButton: b)!
    e.setIntegerValueField(.mouseEventClickState, value: clicks)
    e.post(tap: .cghidEventTap)
    usleep(30_000)
}
func shot(_ n: String) {
    let p = Process()
    p.launchPath = "/usr/sbin/screencapture"
    p.arguments = ["-x", "shots/mouse-\(n).png"]
    p.launch(); p.waitUntilExit()
}
func body() -> CGPoint { let r = pets()[0]; return CGPoint(x: r.midX, y: r.minY + r.height * 0.75) }
var bad = 0
func check(_ what: String, _ ok: Bool) { print(ok ? "ok  " : "FAIL", what, pets()); if !ok { bad += 1 } }

check("one pet", pets().count == 1)
let floor = pets()[0].maxY
let p = body()
post(.leftMouseDown, p); post(.leftMouseUp, p); usleep(500_000); shot("click")
let q = body()
post(.leftMouseDown, q)
for i in 1...20 { post(.leftMouseDragged, CGPoint(x: q.x - CGFloat(i) * 15, y: q.y - CGFloat(i) * 15)) }
usleep(700_000)
check("held in the air", pets()[0].maxY < floor - 100); shot("drag")
post(.leftMouseUp, CGPoint(x: q.x - 300, y: q.y - 300)); usleep(2_500_000)
check("back on the floor", abs(pets()[0].maxY - floor) < 25); shot("dropped")
let d = body()
for c in 1...2 { post(.leftMouseDown, d, clicks: Int64(c)); post(.leftMouseUp, d, clicks: Int64(c)) }
usleep(2_500_000)
check("double click adds a pet", pets().count == 2); shot("two")
let r = body()
post(.rightMouseDown, r, .right); post(.rightMouseUp, r, .right); usleep(900_000); shot("menu")
exit(bad == 0 ? 0 : 1)
