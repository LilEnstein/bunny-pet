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
func others(_ wide: ClosedRange<CGFloat>) -> [CGRect] {
    let all = CGWindowListCopyWindowInfo(.optionOnScreenOnly, kCGNullWindowID) as! [[String: Any]]
    return all.filter { ($0["kCGWindowOwnerName"] as? String ?? "").hasPrefix("B") && ($0["kCGWindowLayer"] as? Int) == 25 }
        .compactMap { CGRect(dictionaryRepresentation: $0["kCGWindowBounds"] as! CFDictionary) }
        .filter { wide.contains($0.width) && $0.height >= $0.width * 0.7 && $0.minY > 40 }
}
func button() -> CGRect? { others(28...28).first }
func panel() -> CGRect? { others(270...290).first }
func click(_ p: CGPoint) { post(.mouseMoved, p); usleep(100_000); post(.leftMouseDown, p); post(.leftMouseUp, p) }
func type(_ s: String) {
    for c in s {
        let e = CGEvent(keyboardEventSource: nil, virtualKey: 0, keyDown: true)!
        var u = Array(String(c).utf16)
        e.flags = [] // else it inherits Cmd from a shortcut just before
        e.keyboardSetUnicodeString(stringLength: u.count, unicodeString: &u)
        e.post(tap: .cghidEventTap); usleep(20_000)
    }
}
func key(_ k: CGKeyCode, _ f: CGEventFlags = []) {
    for d in [true, false] { let e = CGEvent(keyboardEventSource: nil, virtualKey: k, keyDown: d)!; e.flags = f; e.post(tap: .cghidEventTap); usleep(30_000) }
}
func wheel(_ n: Int32) {
    CGEvent(scrollWheelEvent2Source: nil, units: .line, wheelCount: 1, wheel1: n, wheel2: 0, wheel3: 0)!.post(tap: .cghidEventTap); usleep(30_000)
}
func saved() -> String {
    let p = Process(), out = Pipe()
    p.launchPath = "/usr/bin/defaults"; p.arguments = ["read", "local.bebongpet", "pets"]; p.standardOutput = out
    p.launch(); p.waitUntilExit()
    return String(data: out.fileHandleForReading.readDataToEndOfFile(), encoding: .utf8)!
}
func openPanel() {
    post(.mouseMoved, body()); usleep(900_000)
    check("button beside the pet \(button().map { "\($0)" } ?? "none")", button() != nil)
}
func body() -> CGPoint { let r = pets()[0]; return CGPoint(x: r.midX, y: r.minY + r.height * 0.75) }
var bad = 0
func check(_ what: String, _ ok: Bool) { print(ok ? "ok  " : "FAIL", what, pets()); if !ok { bad += 1 } }

if CommandLine.arguments.contains("--again") {
    check("both come back after a restart", pets().count == 2); shot("again")
    exit(Int32(bad))
}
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
key(53); usleep(500_000)

// the panel
post(.mouseMoved, CGPoint(x: 900, y: 200)); usleep(1_200_000)
check("no button away from the pets", button() == nil)
openPanel(); shot("button")
if let b = button() { click(CGPoint(x: b.midX, y: b.midY)) }
usleep(900_000)
check("panel opens", panel() != nil && button() == nil); shot("panel")
if let p = panel() {
    post(.mouseMoved, CGPoint(x: p.midX, y: p.maxY - 100))
    for _ in 1...20 { wheel(1) }
    type("abc"); key(0, .maskCommand); type("Nhớ uống nước nha!"); usleep(1_200_000); shot("changed")
    let s = saved(); print(s)
    check("colour and sentence saved, Cmd+A works", s.contains("20\tNhớ uống nước nha!") )
    key(53); usleep(500_000)
    check("Esc closes it", panel() == nil)
}
openPanel()
if let b = button() { click(CGPoint(x: b.midX, y: b.midY)) }
usleep(900_000); shot("panel2")
if let p = panel() { click(CGPoint(x: p.midX, y: p.maxY - 36)) }
usleep(900_000)
check("the panel's button puts one away", pets().count == 1 && panel() == nil); shot("one")
let e = body()
for c in 1...2 { post(.leftMouseDown, e, clicks: Int64(c)); post(.leftMouseUp, e, clicks: Int64(c)) }
usleep(1_500_000)
print(saved())
exit(bad == 0 ? 0 : 1)
