BEGIN;
ALTER TABLE teaching_plans ADD COLUMN sync_id TEXT;
ALTER TABLE teaching_plans ADD COLUMN sync_updated INTEGER NOT NULL DEFAULT 0;
ALTER TABLE teaching_plans ADD COLUMN sync_deleted INTEGER NOT NULL DEFAULT 0;
UPDATE teaching_plans SET sync_id=lower(hex(randomblob(16)));
CREATE UNIQUE INDEX teaching_plans_sync_id ON teaching_plans(sync_id);
CREATE TRIGGER teaching_plans_sync_insert AFTER INSERT ON teaching_plans
WHEN NEW.sync_id IS NULL
BEGIN
  UPDATE teaching_plans SET sync_id=lower(hex(randomblob(16))), sync_updated=CAST((julianday('now')-2440587.5)*86400000 AS INTEGER) WHERE id=NEW.id;
END;
ALTER TABLE teaching_summaries ADD COLUMN sync_id TEXT;
ALTER TABLE teaching_summaries ADD COLUMN sync_updated INTEGER NOT NULL DEFAULT 0;
ALTER TABLE teaching_summaries ADD COLUMN sync_deleted INTEGER NOT NULL DEFAULT 0;
UPDATE teaching_summaries SET sync_id=lower(hex(randomblob(16)));
CREATE UNIQUE INDEX teaching_summaries_sync_id ON teaching_summaries(sync_id);
CREATE TRIGGER teaching_summaries_sync_insert AFTER INSERT ON teaching_summaries
WHEN NEW.sync_id IS NULL
BEGIN
  UPDATE teaching_summaries SET sync_id=lower(hex(randomblob(16))), sync_updated=CAST((julianday('now')-2440587.5)*86400000 AS INTEGER) WHERE id=NEW.id;
END;
COMMIT;
