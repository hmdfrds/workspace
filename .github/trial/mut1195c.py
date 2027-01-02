import sys; sys.path.insert(0,__file__.replace('\\','/').rsplit('/',1)[0])
import mutlib
V='pkg/script/serve.blood'; W='pkg/script/count_win.c'
P='pkg/pages/servers.blood'
mutlib.run([
(V,'spent * 10_000 /','spent * 100 /'),
(V,'hundredths(spent - std.num.min(s.spent, spent), now - s.counted)','hundredths(spent, now - s.counted)'),
(V,'    s.counted = now\n',''),
(V,'    s.spent = spent\n',''),
(V,'now - s.counted >= COUNTS','true'),
(W,'all.TotalUserTime.QuadPart + all.TotalKernelTime.QuadPart','all.ThisPeriodTotalUserTime.QuadPart * 0'),
(W,'i < all->NumberOfProcessIdsInList; i++) {','i < 1; i++) {'),
(W,'AssignProcessToJobObject(job, p)','job != NULL'),
(W,'while (last == SOME) last = gather(job);','(void)gather; last = last == SOME ? NOBODY : last;'),
(W,'else if (lives(p.th32ProcessID)) so_far = REFUSED;','else (void)lives;'),
],['pkg/script','-k','#1195'])
mutlib.run([
(P,'(t.cores + 5) / 10','t.cores / 10'),
(P,'for_long(now - t.at)','for_long(now - now)'),
],['pkg/pages','-k','#1195'])
