# Sign in

A person signs in with *one* password, and stays signed in for **30 days**. The old way with a code by mail is ~~still there~~ gone.

> The token is never written into a log. This is a rule for *every* service.

![](login.board)

## What each part does

| Part | Job | Limit |
|:-----|:----|------:|
| **Browser** | Shows the page and keeps the cookie | 30 days |
| `auth-api` | Checks the password and makes a token | 5 tries a minute |
| Postgres | Holds the people and their password hashes | 200 connections |

- [ ] Ask what happens when Postgres is away
- [x] Write down the limits

```java
if (tries.count(person) > 5) throw new TooMany();
```
