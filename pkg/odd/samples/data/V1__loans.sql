-- adds the größe
CREATE TABLE IF NOT EXISTS "loan" (id bigint primary key, title varchar(20) default 'it''s');
ALTER TABLE loan ADD COLUMN size int, DROP COLUMN old;
/* later */ alter table `loan` rename column title to name;
INSERT INTO loan VALUES (1, 'a;b');
DROP INDEX loan_ix;
