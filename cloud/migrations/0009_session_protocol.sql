-- End-to-end encryption removed (docs/design/cloud-e2ee-removal.md): the protocol each session last spoke,
-- so a library is made plaintext only once no app that encrypts (0.2.7–0.2.13, protocol 3 here) still syncs
-- the account. 0: not seen since this column came; its app_version says.
ALTER TABLE sessions ADD COLUMN protocol INTEGER NOT NULL DEFAULT 0;
