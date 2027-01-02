import sys; sys.path.insert(0,__file__.replace('\\','/').rsplit('/',1)[0])
import mutlib
V='app/page_view.blood'; C='app/custom.blood'; G='app/pages.blood'; W='app/window.blood'; O='app/work.blood'; S='app/state.blood'; M='app/menu.blood'
mutlib.run([
(V,"if s.above.search.id == page && s.search.naming is .None { [esc] }","if s.above.search.id == page { [esc] }"),
(V,"let _ = s.unwatched(); s.page_view.view = 0;","s.page_view.view = 0;"),
(V,"if at != p.at || seen != p.seen { browser.place","if false { browser.place"),
(V,"if covered != p.covered { browser.cover","if false { browser.cover"),
(V,"{ s.page_view.keys = true; scene.input_with(mut s, .Focus { id: custom.keys_id(custom_home()) }, draw, on); return }","return"),
(V,"{ scene.input_with(mut s, .Key { key: .Tab, mods: ui.Mods { shift: back } }, draw, on); return }","return"),
(V,"(r.right() * scale).round().to_i32() - x","(r.w * scale).round().to_i32()"),
(C,".Some(.Page(.Closed { view })) => news.push(.Closed { view })",".Some(.Page(.Closed { .. })) => {}"),
(C,"s.custom.look() }","}"),
(G,".Custom => s.custom.measure(scene, custom_home())",".Custom => false"),
(W,"let ground = if s.shows_custom() {","let ground = if false {"),
(O,"    s.custom.look()\n",""),
(S,", keys: [number_of(k, m) for (k, m) in OURS] }"," }"),
(M,".Custom => s.custom.unread()",".Custom => 0"),
('pkg/custom/list.blood','v.on_input() { move _e => .Pass }',''),
('pkg/browser/heard_win.c',"held == ('f' | 1u << 16)","held == ('F' | 1u << 16)"),
],['app','-k','#1153','--timeout','300'])
