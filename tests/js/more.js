// loops
let s = ""
for (let i = 0; i < 5; i++) { if (i == 1) continue; if (i == 4) break; s += i }
console.log(s)
let n = 0; while (true) { n++; if (n > 3) break; if (n == 2) { continue } s += n } console.log(s, n)
do { n-- } while (n > 0); console.log(n)
for (const ch of "héy") s += "[" + ch + "]"
console.log(s)
outer(3)
function outer(k) { for (let i = 0; i < k; i++) for (let j = 0; j < k; j++) { if (j == i) continue; if (j > 1) break; s += i * j } console.log(s) }
const fs = []; for (let i = 0; i < 3; i++) { fs.push(() => i) } console.log(fs.map(f => f()).join())
const gs = []; for (const v of [7, 8]) gs.push(() => v); console.log(gs[0](), gs[1]())
for (var w = 0; w < 2; w++) {} console.log(w)
for (let i = 10, j = 0; i > j; i -= 3, 0) { j++; if (i < 0) break; s = i + ":" + j } console.log(s)
// switch
function sw(v) { switch (v) { case 1: return "one"; case "a": case "b": s = "ab"; break; default: s = "def"; case 9: s += "9" } return s }
console.log(sw(1), sw("a"), sw("b"), sw(5), sw(9))
for (const v of [1, 2, 3]) { switch (v) { case 2: continue; default: break } console.log("v", v) }
// functions
function add(a, b = 10, ...more) { return a + b + more.length } console.log(add(1), add(1, 2), add(1, 2, 3, 4), add(1, undefined))
const fact = n => n <= 1 ? 1 : n * fact(n - 1); console.log(fact(5), (function (x) { return x + 1 })(2), (() => { return 3 })())
const mk = (a) => { let c = a; return { inc: () => ++c, get() { return c } } }; const m = mk(5); m.inc(); m.inc(); console.log(m.get())
const objf = ({ x, y = 2 }, [z]) => ({ sum: x + y + z }); console.log(objf({ x: 1 }, [3]).sum)
console.log(early()); function early() { return "hoisted" }
// this
const cat = { n: "Tom", list: [1, 2], go() { return this.list.map(x => this.n + x).join() }, chain() { this.n += "!"; return this } }
console.log(cat.go(), cat.chain().chain().n)
// try
function t(v) { try { if (v == 1) throw new Error("bad"); if (v == 2) return "ret"; if (v == 3) throw "text"; return "fine" } catch (e) { return "caught " + (e.message || e) } finally { console.log("fin") } }
console.log(t(0), t(1), t(2), t(3))
try { null.x } catch { console.log("null read") }
try { try { throw new Error("in") } finally { console.log("f2") } } catch (e) { console.log(e.message) }
// texts
const h = "  Hello World "; console.log(h.trim() + "|", h.trim().split(" ").length, "a,b,c".split(",").join("+"), "abc".split("").reverse().join(""))
console.log("hello".replace("l", "L"), "hello".replaceAll("l", "L"), "abc".includes("b"), "abc".startsWith("ab"), "abc".endsWith("bc"), "abcabc".lastIndexOf("b"))
console.log("abcdef".slice(1, 3), "abcdef".slice(-2), "abcdef".substring(4, 1), "abc".charAt(1), "abc"[2], "abc"[9], "ab".repeat(3), "7".padStart(3, "0"), "7".padEnd(3, "-") + "|")
console.log((3.14159).toFixed(2), (5).toString() + 1, String(12) + 1, Number("12") + 1, parseInt("42px"), parseFloat("3.5abc"), Number.isInteger(4), isNaN("abc"), Number(true))
console.log(Math.floor(2.7), Math.ceil(2.1), Math.round(2.5), Math.round(-2.5), Math.abs(-3), Math.min(3, 1, 2), Math.sqrt(16), Math.sign(-3), Math.trunc(-2.7), Math.hypot(3, 4), Math.max())
console.log("é".length, "ñandú".toUpperCase().length, "a\tb\\n\u0041\x42", 'it\'s', "line\nbreak")
console.log([1, 2, 3] + "", [] + "", String([1, [2, 3]]), `${[1, 2]}`)
if (s) if (!s) console.log("no"); else console.log("dangling else")
const big = { a: { b: [ { c: 1 }, { c: 2 } ] } }; big.a.b[1].c++; big.a.b[0]["c"] += 4; console.log(big.a.b[1].c, big.a.b[0].c)
let u; console.log(u === undefined, u == null, null == undefined, null === null); u = u || {}; u.k = 1; console.log(u.k)
let chain = a1 => b1 => c1 => a1 + b1 + c1; console.log(chain(1)(2)(3))
console.log("end")
