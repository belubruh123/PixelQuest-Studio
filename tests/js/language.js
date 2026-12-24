// variables, texts, numbers
let a = 1, b = 2.5; const c = "hi"; var d
console.log(a + b, a + "x" + b, c.length, 7 / 2, 6 / 2, 7 % 3, -7 % 3, 2 ** 10)
console.log(`sum ${a + b} and ${c.toUpperCase()} ${[1,2,3].length}`)
console.log("a" + 1 + 2, 1 + 2 + "a", "5" * 2, +"42" + 1, -"3")
console.log(0.1 + 0.5, 1 / 3 > 0.33, 1e3, 0xff, 1_000)
console.log(typeof a, typeof c, typeof d, typeof {}, typeof (() => 1), typeof true)
console.log(!!0, !!"", !!"a", !null, !!NaN, !![] )
console.log(0 || "zero", "" || "empty", 5 || 1, 0 ?? 9, null ?? 9, 0 && 3, 2 && 3, null || undefined || 7)
let i = 5; console.log(i++, i, ++i, i--, --i); i += 10; i -= 1; i *= 2; i /= 4; console.log(i); i **= 2; i %= 7; console.log(i)
let n1 = null; n1 ??= 4; n1 ||= 5; n1 &&= 6; console.log(n1)
console.log(1 < 2 && 2 < 3, 1 === 1, "1" === 1, 1 !== 2, "a" < "b", !(1 > 2))
console.log(5 & 3, 5 | 3, 5 ^ 3, ~5, 1 << 4, -16 >> 2, -1 >>> 28)
console.log(a > 0 ? "yes" : "no", a > 5 ? "yes" : a > 0 ? "mid" : "no", false ? 1 : null ?? "n")
// lists
const l = [3, 1, 2]; l.push(9, 8); l[5] = 7
console.log(l.join("-"), l.length, l[0], l[l.length - 1], l.indexOf(9), l.includes(4), l.indexOf(99))
console.log(l.pop(), l.shift(), l.unshift(100), l.join(), l.slice(1, 3).join(), l.slice(-2).join(), l.splice(1, 2, "x", "y", "z").join(), l.join())
console.log([1,2,3,4].map(x => x * 2).filter((x, i) => x > 2 && i < 3).reduce((s, x) => s + x, 0))
console.log([5, 25, 100, 1].sort((a, b) => a - b).join(), ["b","a","c"].sort().reverse().join(), [1,[2,[3]]].flat().length)
console.log([1,2,3].find(x => x > 1), [1,2,3].findIndex(x => x > 5), [1,2].some(x => x > 1), [1,2].every(x => x > 1), [1,2].concat([3], 4).join())
const [p, , q = 5, ...r] = [1, 2, undefined, 4, 5]; console.log(p, q, r.join())
let x1 = 1, y1 = 2; [x1, y1] = [y1, x1]; console.log(x1, y1)
console.log([...l, ...[1, 2]].length, Math.max(...[1, 9, 3]), Array.from({ length: 3 }, (_, i) => i * i).join(), new Array(3).fill(0).join())
console.log(Array.isArray([]), Array.isArray({}), [undefined, 1].length, [1,,3].length)
// objects
const o = { name: "Tom", age: 3, "last name": "Cat", hi() { return "I am " + this.name }, bye: function () { return this.age }, arrow: () => 5, a, [c + 1]: 8 }
console.log(o.name, o["last name"], o.hi(), o.bye(), o.arrow(), o.a, o.hi1, o.nothing, "age" in o, "zzz" in o)
o.age++; o.age += 2; o.z = { deep: { er: 1 } }; o.z.deep.er += 5; delete o.name; console.log(o.age, o.z.deep.er, o.name, Object.keys(o).join())
const { age, z: { deep }, nope = "def", ...others } = o; console.log(age, deep.er, nope, Object.keys(others).length)
for (const k in { x: 1, y: 2 }) console.log("key", k)
for (const [k, v] of Object.entries({ x: 1, y: 2 })) { console.log(k, v) }
console.log(JSON.stringify({ a: [1, 2, { b: "q\"" }], d: true }), JSON.stringify([]), JSON.stringify("x"))
console.log({ ...{ a: 1, b: 2 }, b: 3 }.b, Object.values({ a: 4, b: 5 }).join(), Object.assign({}, { q: 1 }, { w: 2 }).w)
console.log(o?.z?.deep?.er, o?.nope?.deep, o.nope?.(), o.hi?.(), o.nope?.a.b.c.d(), o.z?.["deep"].er)
