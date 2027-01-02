import sys; sys.path.insert(0,__file__.replace('\\','/').rsplit('/',1)[0])
import mutlib
V='pkg/pages/version.blood'; A='pkg/pages/about.blood'
mutlib.run([
(V,'u.script == o.script && u.view == o.view','u.script == o.script'),
(V,'script: o.script, view: o.view','script: o.script'),
(V,'acts: u.acts.clone(), view: u.view.clone()','acts: u.acts.clone()'),
(A,' && o.view is .None',''),
('pkg/pages/keeper.blood',' view: .None,',''),
],['pkg/pages'])
