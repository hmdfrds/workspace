import sys; sys.path.insert(0,__file__.replace('\\','/').rsplit('/',1)[0])
import mutlib
V='pkg/pages/version.blood'; A='pkg/pages/about.blood'; K='pkg/pages/keeper.blood'
mutlib.run([
(V,'u.source == o.source && u.view == o.view','u.source == o.source'),
(V,'u.source == o.source && u.view','u.view'),
(V,'source: o.source, view: o.view','source: o.source'),
(V,'source: o.source, view: o.view','view: o.view'),
(V,'acts: u.acts.clone(), view: u.view.clone()','acts: u.acts.clone()'),
(A,' && o.view is .None',''),
(K,' view: .None,',''),
(K,'Used { script: "",','Used {'),
(K,'Used { script: "", view: .None,','Used { script: "", view: .None, source: [],'),
],['pkg/pages'])
