# Secrets and their details

31 December 2026, issue #925. "i also can keep like host, username and stuff right. maybe a db credentials. maybe login credentials. idk maybe more." How a password is kept, hidden and used is older (#169) and stands in the heads of `pkg/vault`, `pkg/secrets` and `pkg/command`.

```mermaid
flowchart LR
  F["orders-db<br/>password, encrypted<br/>host, port, user, plain"]
  F -->|"||•••• orders-db||"| N["a note: a click copies the password"]
  F -->|"PGPASSWORD=orders-db"| C["a command gets the password, and prints dots"]
  F -->|"PGHOST=orders-db.host"| C
  F -->|"secret.exe names"| A["the AI reads name, host, port and user"]
```

![The page Secrets with details, and the form behind Edit](https://github.com/hmdfrds/workspace-evidence/blob/main/docs/design/pictures/secret-details.png?raw=true)

## What was decided

| Decision | Why | Not taken |
|---|---|---|
| One hidden value for each secret, and a list of plain details | a sign on a page, Copy and `SSH_ASKPASS=` each mean exactly one value | several hidden values, as 1Password and Bitwarden have them: each sign would have to say which one |
| Details are free names and values | "maybe more" needs no new code, and no secret ever has the wrong kind | fixed kinds. 1Password has [about twenty](https://support.1password.com/item-categories/); [Bitwarden](https://bitwarden.com/help/custom-fields/) and [pass](https://www.passwordstore.org/) let you name your own fields |
| "SSH", "Database" and "Login" only put empty rows there | nobody types "host" and "port" by hand, and an empty row is not saved | a kind in the file |
| A detail is taken with `secret.name`, a dot and its name | as [`op://vault/item/field`](https://www.1password.dev/cli/secret-reference-syntax/): when a server moves, the scripts stay as they are | writing the host into every script |
| Details are not hidden from the AI | without the host it has to ask, and asking is what this saves | |
| One that reads like a password is pointed out, and still saved | it lies in the file as plain words. "password hint" is one too, so nobody is kept from it | hiding it by itself |

(Sources read on 31 December 2026.)

## What has to hold

| | Test |
|---|---|
| Nothing is written before Save, and nothing at all by Escape or by going elsewhere | `pkg/secrets/edit_tests.blood` |
| Undo brings back what the file held, also after the secret got another name | `pkg/secrets/edit_tests.blood` |
| Another name takes the details along | `pkg/secrets/edit_tests.blood` |
| What a command prints of a detail is not made dots: `5432` or `localhost` would vanish from every answer | `pkg/command/command_tests.blood` |
| An ordinary detail never gets the warning | `pkg/secrets/edit_tests.blood` |
