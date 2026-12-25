-- The truth: every version of every document, whole. Rows are only ever added (D5).
-- body is the last column, so that lists can be read without it.
CREATE TABLE revision (
    seq      INTEGER PRIMARY KEY AUTOINCREMENT,
    document TEXT    NOT NULL,
    rev      INTEGER NOT NULL,
    -- Rights go by the kind, so an id that starts with another kind is refused.
    kind     TEXT    NOT NULL CHECK (document = kind OR document GLOB kind || '-*'),
    time     INTEGER NOT NULL,
    role     TEXT    NOT NULL CHECK (role IN ('owner', 'ai')),
    session  TEXT,
    request  TEXT    UNIQUE,
    what     TEXT    NOT NULL,
    archived INTEGER NOT NULL CHECK (archived IN (0, 1)),
    tags     TEXT    NOT NULL CHECK (json_valid(tags)),
    fields   TEXT    NOT NULL CHECK (json_valid(fields)),
    title    TEXT    NOT NULL,
    body     TEXT    NOT NULL,
    UNIQUE (document, rev)
) STRICT;

CREATE TRIGGER revision_is_never_changed BEFORE UPDATE ON revision
BEGIN SELECT RAISE(ABORT, 'history is never changed'); END;

CREATE TRIGGER revision_is_never_deleted BEFORE DELETE ON revision
BEGIN SELECT RAISE(ABORT, 'history is never deleted'); END;

-- REPLACE deletes the old row without asking the trigger above (sqlite.org/lang_conflict.html), so it is met here.
CREATE TRIGGER revision_is_never_replaced BEFORE INSERT ON revision
WHEN EXISTS (SELECT 1 FROM revision WHERE seq = NEW.seq)
  OR EXISTS (SELECT 1 FROM revision WHERE request = NEW.request)
BEGIN SELECT RAISE(ABORT, 'history is never replaced'); END;

-- Two programs that read the same version cannot both write the next one.
CREATE TRIGGER revision_follows_the_last BEFORE INSERT ON revision
WHEN NEW.rev <> 1 + (SELECT coalesce(max(rev), 0) FROM revision WHERE document = NEW.document)
BEGIN SELECT RAISE(ABORT, 'stale'); END;

-- The same rule as Kind::writers, for every program that writes to this file. A test compares the two (D4).
CREATE TRIGGER revision_belongs_to_the_owner BEFORE INSERT ON revision
WHEN NEW.role <> 'owner' AND NEW.kind IN ('day', 'approval', 'settings')
BEGIN SELECT RAISE(ABORT, 'only the owner writes this'); END;

-- Pictures that texts show. A text names one by its id, so a picture is never changed either.
CREATE TABLE picture (
    id   INTEGER PRIMARY KEY AUTOINCREMENT,
    time INTEGER NOT NULL,
    data BLOB    NOT NULL
) STRICT;

CREATE TRIGGER picture_is_never_changed BEFORE UPDATE ON picture
BEGIN SELECT RAISE(ABORT, 'pictures are never changed'); END;

CREATE TRIGGER picture_is_never_deleted BEFORE DELETE ON picture
BEGIN SELECT RAISE(ABORT, 'pictures are never deleted'); END;

CREATE TRIGGER picture_is_never_replaced BEFORE INSERT ON picture
WHEN EXISTS (SELECT 1 FROM picture WHERE id = NEW.id)
BEGIN SELECT RAISE(ABORT, 'pictures are never replaced'); END;

-- Everything below can be built again from the first table.
CREATE TABLE current (
    document TEXT    PRIMARY KEY,
    kind     TEXT    NOT NULL,
    seq      INTEGER NOT NULL,
    created  INTEGER NOT NULL
) STRICT, WITHOUT ROWID;
CREATE INDEX current_by_kind ON current (kind, seq);

CREATE TABLE link (
    source TEXT NOT NULL,
    target TEXT NOT NULL,
    PRIMARY KEY (source, target)
) STRICT, WITHOUT ROWID;
CREATE INDEX link_by_target ON link (target);

CREATE VIRTUAL TABLE words USING fts5 (document UNINDEXED, title, body, tokenize = 'unicode61 remove_diacritics 2');
