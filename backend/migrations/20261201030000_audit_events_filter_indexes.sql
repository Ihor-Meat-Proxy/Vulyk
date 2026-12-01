-- Indexes for admin audit-event list filters (actor + resource lookup).
CREATE INDEX IF NOT EXISTS audit_events_actor_user_id_idx
    ON audit_events (actor_user_id)
    WHERE actor_user_id IS NOT NULL;

CREATE INDEX IF NOT EXISTS audit_events_resource_idx
    ON audit_events (resource_type, resource_id);
