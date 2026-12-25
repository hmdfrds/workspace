import subprocess,re,collections
B='C:/Users/Firda/src/'
def g(r,*a): return subprocess.run(['git','-C',B+r,*a],capture_output=True,text=True,encoding='utf8',errors='replace').stdout
print('== words for sign-in in titles of commits touching the auth folders')
F={'thingsboard-master-history':['application/src/main/java/org/thingsboard/server/service/security/auth','ui-ngx/src/app/core/auth','ui-ngx/src/app/modules/login'],
'dspace-main-history':['dspace-api/src/main/java/org/dspace/authenticate','dspace-server-webapp/src/main/java/org/dspace/app/rest/security','dspace-server-webapp/src/main/java/org/dspace/app/rest/login'],
'dspace-angular-main-history':['src/app/core/auth','src/app/login-page','src/app/shared/log-in']}
for r,p in F.items():
    t=[l for l in g(r,'log','--no-merges','--format=%h %s','--since=2024-12-25','--',*p).splitlines() if l]
    c=collections.Counter()
    for l in t:
        for n,x in dict(login=r'log-?\s?in|sign-?\s?in',auth=r'auth',token=r'token|jwt|session',pw=r'password|2fa|mfa|oauth|saml|shib|orcid|ldap').items():
            if re.search(x,l,re.I): c[n]+=1
    print(r,len(t),dict(c))
print('== titles that speak of something failing')
P=r'\b(timeout|timed out|time out|retry|retries|null|npe|race|deadlock|duplicate[sd]?|twice|concurren\w*|error handling|exception|expired?|fail\w*|not found|40[0-9]|50[0-9]|unavailable|disconnect\w*|reconnect\w*|lost)\b'
for r in list(F)+['prometheus-charts-main-history']:
    t=[l for l in g(r,'log','--no-merges','--format=%s','--since=2025-12-25').splitlines() if l and not re.search(r'\btests?\b',l,re.I)]
    fx=[l for l in t if re.search(r'\bfix',l,re.I)]
    h=[l for l in fx if re.search(P,l,re.I)]
    print(r,'all',len(t),'fix',len(fx),'fix+failure',len(h)); print('   ',h[:6])
print('== mermaid sequence diagrams in clones: alt/else/opt/critical/break')
