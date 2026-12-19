-- End-to-end encryption removed (docs/design/cloud-e2ee-removal.md): when an encrypted library was made
-- plaintext. Such a library is only for apps that know (protocol 4), and is never encrypted again.
ALTER TABLE libraries ADD COLUMN decrypted_at INTEGER;
