use redb::{Database, TableDefinition};
use std::path::Path;

const SNAPSHOTS: TableDefinition<&str, &[u8]> = TableDefinition::new("snapshots");
const BRAINS: TableDefinition<u64, &[u8]> = TableDefinition::new("brains");

pub struct Store {
    db: Database,
}

impl Store {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, Box<dyn std::error::Error>> {
        if let Some(parent) = path.as_ref().parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        let db = Database::create(path)?;
        let write_txn = db.begin_write()?;
        {
            let _ = write_txn.open_table(SNAPSHOTS)?;
            let _ = write_txn.open_table(BRAINS)?;
        }
        write_txn.commit()?;
        Ok(Self { db })
    }

    pub fn put_snapshot(
        &self,
        branch_id: &str,
        bytes: &[u8],
    ) -> Result<(), Box<dyn std::error::Error>> {
        let write_txn = self.db.begin_write()?;
        {
            let mut table = write_txn.open_table(SNAPSHOTS)?;
            table.insert(branch_id, bytes)?;
        }
        write_txn.commit()?;
        Ok(())
    }

    pub fn get_snapshot(
        &self,
        branch_id: &str,
    ) -> Result<Option<Vec<u8>>, Box<dyn std::error::Error>> {
        let read_txn = self.db.begin_read()?;
        let table = read_txn.open_table(SNAPSHOTS)?;
        Ok(table.get(branch_id)?.map(|v| v.value().to_vec()))
    }

    pub fn put_brain(&self, agent_id: u64, bytes: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
        let write_txn = self.db.begin_write()?;
        {
            let mut table = write_txn.open_table(BRAINS)?;
            table.insert(agent_id, bytes)?;
        }
        write_txn.commit()?;
        Ok(())
    }
}
