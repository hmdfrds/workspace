Both guards on `main`, run in a throwaway clone:

```
$ git commit --allow-empty -m probe        (on main)
refused: no commits on main; work on the issue's branch (docs/PROCESS.md)
exit 1
$ git commit --no-verify --allow-empty -m probe && git push origin main
remote: error: GH013: Repository rule violations found for refs/heads/main.        
remote: Review all repository rules at https://github.com/hmdfrds/tavern/rules?ref=refs%2Fheads%2Fmain        
remote: - Changes must be made through a pull request.        
remote: - Required status check "review/independent" is expected.        
To https://github.com/hmdfrds/tavern.git
 ! [remote rejected] main -> main (push declined due to repository rule violations)
error: failed to push some refs to 'https://github.com/hmdfrds/tavern.git'
$ git switch -c probe origin/main && git commit --allow-empty -m probe
[probe aeb1873] probe
```
