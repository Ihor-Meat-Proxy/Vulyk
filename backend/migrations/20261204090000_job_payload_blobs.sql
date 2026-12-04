-- #427: store large ingest job bodies by reference instead of inlining in jobs.payload.
CREATE TABLE IF NOT EXISTS job_payload_blobs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    content TEXT NOT NULL,
    byte_len INTEGER NOT NULL CHECK (byte_len >= 0),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS job_payload_blobs_created_at_idx
    ON job_payload_blobs (created_at);
