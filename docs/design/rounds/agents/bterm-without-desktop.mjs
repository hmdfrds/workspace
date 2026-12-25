// The trial needs no links and no notifications: ui.desktop does not build on this Windows (its C part is refused), so it is taken out.
import fs from 'node:fs'
const T = process.argv[2] + '/apps/bterm/'
let m = fs.readFileSync(T + 'main.blood', 'utf8')
const cut = (from, to, by) => { const a = m.indexOf(from), b = m.indexOf(to, a); if (a < 0 || b < 0) throw new Error(from); m = m.slice(0, a) + by + m.slice(b) }
cut('priv fn dm_open_link(', 'priv fn dm_handle_osc_ext(', 'priv fn dm_open_link(target: ui.terminal.LinkTarget, allow_local_reveal: bool) { let _ = (target, allow_local_reveal) }\n\n')
cut('priv fn dm_handle_osc_ext(', 'priv fn dm_dispatch_actions(', 'priv fn dm_handle_osc_ext(ext: vt.OscExtEvent, mut notif_buf: Vec<DmNotifPending>) { let _ = ext; notif_buf.clear() }\n\n')
cut('let err_opt: Option<str> = try {\n                ui.desktop.reveal_file', 'if err_opt is .Some(err_msg) {', 'let err_opt: Option<str> = if norm.is_empty() { .Some("No path") } else { .None }\n            ')
m = m.replace(/ui\.desktop\.Host, /g, '').replace(/ *ui\.desktop\.DesktopSys,\n/, '').replace(', ui.desktop.Host.Live }', ' }')
fs.writeFileSync(T + 'main.blood', m)
let w = fs.readFileSync(T + 'worker.blood', 'utf8'); fs.writeFileSync(T + 'worker.blood', w.replace(/ui\.desktop\.Host, /g, ''))
let p = fs.readFileSync(T + 'package.blood', 'utf8'); fs.writeFileSync(T + 'package.blood', p.replace(/.*"ui\.desktop".*\n/, ''))
