-- After a restore the rows keep their old ids, but the counters of the
-- auto-increment columns still start from 1. This moves each counter to the
-- biggest id, so that the next new row does not collide with an old one.
DO $$
DECLARE
t text;
BEGIN
    FOREACH t IN ARRAY ARRAY[
        'projects',
        'users',
        'translation_suggestions',
        'project_suggestions',
        'audit_log'
    ]
    LOOP
        EXECUTE format(
            'SELECT setval(pg_get_serial_sequence(%L, ''id''), COALESCE(MAX(id), 1), COUNT(*) > 0) FROM %I',
            t, t
        );
END LOOP;
END
$$;
