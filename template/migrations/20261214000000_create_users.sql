CREATE TABLE users (
    id uuid PRIMARY KEY,
    name text COLLATE "C" NOT NULL,
    email text NOT NULL CONSTRAINT users_email_key UNIQUE,
    age integer NOT NULL CHECK (age BETWEEN 0 AND 150),
    created_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX users_name_id_idx ON users (name, id);
