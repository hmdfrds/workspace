import fs from 'node:fs'
const T = process.argv[2] + '/apps/bterm/'
let p = fs.readFileSync(T + 'package.blood', 'utf8').replace(/\r\n/g, '\n')
p = p.replace(/Dep \{ name: "([^"]+)"/g, 'Dep { name: "$1", source: .Blood').replace(/.*marks: \[\.Test.*\n/, '')
fs.writeFileSync(T + 'package.blood', p)
let m = fs.readFileSync(T + 'main.blood', 'utf8').replace(/\r\n/g, '\n')
m = m.replace('dm_SHOT_WIN_MAX_WAIT_NS: u64 = 2_000_000_000u64', 'dm_SHOT_WIN_MAX_WAIT_NS: u64 = 25_000_000_000u64').replace('dm_SHOT_SETTLE_NS: u64 = 80_000_000u64', 'dm_SHOT_SETTLE_NS: u64 = 4_000_000_000u64')
fs.writeFileSync(T + 'main.blood', m)
