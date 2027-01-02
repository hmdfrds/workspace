import sys; sys.path.insert(0,__file__.replace('\\','/').rsplit('/',1)[0])
import mutlib
I='pkg/custom/in_page.blood'; C='pkg/custom/custom.blood'; V='app/page_view.blood'; A='pkg/custom/answers.blood'
mutlib.run([
(I,"return secrets.has(k) ? '' : k }","return k }"),
(I,"attributes: true, attributeFilter: ['type'] }","attributes: false }"),
(I,"|| SECRET.test(el.getAttribute('autocomplete') ?? '')",""),
(I,"if (writing || down) late = true","if (writing) late = true"),
(I,"if (writing || down) late = true","if (down) late = true"),
(I,"if (late && !writing && !down) {","if (false) {"),
(I,"++chain > 20","++chain > 2000"),
(I,"hands > 0 || (carried &&","hands > 0 || (false &&"),
(I,"crypto.getRandomValues(new Uint32Array(1))[0] * 2 ** 20","0"),
(I,"catch (e) { wrong = { e } } }","catch (e) { wrong = { e }; break } }"),
(I,"if (wrong) throw wrong.e","if (false) throw wrong.e"),
(C,"if s.calls.any(|c| !c.act && c.view == view) {","if false {"),
(V,".Anew { view } => s.jobs.push(.Page(.Closed { view }))",".Anew { .. } => {}"),
(A,"if kind.contains(\"xml\") ||","if"),
],['app','-k','#1153','--timeout','300'])
