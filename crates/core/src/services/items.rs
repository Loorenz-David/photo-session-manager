use crate::{
    Error, Result,
    domain::{
        attribute::Provenance,
        item::{Item, ItemOrigin, NewItem},
        session::SessionDto,
    },
    mechanisms::{
        house_sku::{CANDIDATES, day_code, house_number, house_prefix, house_sku},
        naming::folder_key,
        time::now_ms,
    },
    ports::{
        clock::Clock,
        commerce::CommerceAdapter,
        store::{Store, StoreTx},
    },
};

/// MC-H2.5: a shop search result with the address of its first picture (when the shop has one).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShopResult {
    pub item: Item,
    pub thumbnail_url: Option<String>,
}

pub struct ItemsService<'a> {
    store: &'a dyn Store,
    clock: &'a dyn Clock,
    commerce: Option<&'a dyn CommerceAdapter>,
}

impl<'a> ItemsService<'a> {
    pub fn new(store: &'a dyn Store, clock: &'a dyn Clock) -> Self {
        Self {
            store,
            clock,
            commerce: None,
        }
    }

    pub fn with_commerce(mut self, commerce: Option<&'a dyn CommerceAdapter>) -> Self {
        self.commerce = commerce;
        self
    }

    /// Local items whose SKU, title or (SH5, CR17) barcode contains `query` (trimmed,
    /// case-insensitive).
    pub fn search_local(&self, query: &str) -> Result<Vec<Item>> {
        let needle = query.trim().to_lowercase();
        if needle.is_empty() {
            return Ok(Vec::new());
        }
        let mut items = Vec::new();
        self.store.transaction(&mut |tx| {
            items = tx
                .items()?
                .into_iter()
                .filter(|item| {
                    item.sku.to_lowercase().contains(&needle)
                        || item.title.to_lowercase().contains(&needle)
                        || item
                            .barcode
                            .as_deref()
                            .is_some_and(|b| b.to_lowercase().contains(&needle))
                })
                .collect();
            Ok(())
        })?;
        Ok(items)
    }

    /// Shop matches that are not already represented by a local item or link.
    pub fn search_shop(&self, query: &str) -> Result<Vec<Item>> {
        Ok(self
            .search_shop_pictures(query)?
            .into_iter()
            .map(|result| result.item)
            .collect())
    }

    /// MC-H2.5: `search_shop` with each result's picture address (`thumbnail_url`) kept.
    pub fn search_shop_pictures(&self, query: &str) -> Result<Vec<ShopResult>> {
        if query.trim().is_empty() {
            return Ok(Vec::new());
        }
        let Some(adapter) = self.commerce else {
            return Ok(Vec::new());
        };
        let links = self.store.all_item_links("shopify")?;
        let mut items = Vec::new();
        let hits = adapter.item_find(query)?;
        // CR32: the local items of the hits' SKUs only (each answered by the SKU's index).
        let mut local: Vec<Item> = Vec::new();
        self.store.transaction(&mut |tx| {
            local.clear();
            for sku in hits.iter().filter_map(|hit| hit.sku.as_deref()) {
                local.extend(tx.items_by_sku_range(sku, &format!("{sku}\0"))?);
            }
            Ok(())
        })?;
        {
            for hit in hits {
                if links.iter().any(|link| link.external_id == hit.external_id) {
                    continue;
                }
                let Some(sku) = hit.sku else {
                    continue;
                };
                if local.iter().any(|item| item.sku == sku)
                    || items
                        .iter()
                        .any(|result: &ShopResult| result.item.sku == sku)
                {
                    continue;
                }
                items.push(ShopResult {
                    item: Item {
                        id: 0,
                        folder_key: folder_key(&sku)?,
                        sku,
                        barcode: hit.barcode,
                        item_type: hit.item_type.unwrap_or_default(),
                        title: hit.title,
                        origin: ItemOrigin::Linked,
                        external_id: Some(hit.external_id),
                        created_at: 0,
                        updated_at: 0,
                    },
                    thumbnail_url: hit.thumbnail_url,
                });
            }
        }
        Ok(items)
    }

    /// Combined lookup retained for existing service callers.
    pub fn search(&self, query: &str) -> Result<Vec<Item>> {
        let mut items = self.search_local(query)?;
        items.extend(self.search_shop(query)?);
        Ok(items)
    }

    /// MC-22 proposal: `<prefix>-<NNNN>` with `NNNN` = 1 + the largest `n` among local SKUs matching
    /// `^<prefix>-(\d+)$` exactly (case-sensitive), or 1; zero-padded to at least 4 digits.
    /// `prefix` is the `sku_prefix` setting; absent or empty → no proposal.
    pub fn next_sku(&self, prefix: Option<&str>) -> Result<Option<String>> {
        let Some(prefix) = prefix.filter(|p| !p.is_empty()) else {
            return Ok(None);
        };
        let mut largest = 0_u64;
        let from = format!("{prefix}-");
        let to = format!("{prefix}.");
        self.store.transaction(&mut |tx| {
            for item in tx.items_by_sku_range(&from, &to)? {
                let number = item
                    .sku
                    .strip_prefix(prefix)
                    .and_then(|rest| rest.strip_prefix('-'))
                    .filter(|digits| {
                        !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
                    })
                    .and_then(|digits| digits.parse::<u64>().ok());
                if let Some(number) = number {
                    largest = largest.max(number);
                }
            }
            Ok(())
        })?;
        let next = largest
            .checked_add(1)
            .ok_or_else(|| Error::InvalidValue("SKU sequence exhausted".into()))?;
        let local = format!("{prefix}-{next:04}");
        if let Some(adapter) = self.commerce {
            for offset in 0..50_u64 {
                let candidate = format!("{prefix}-{:04}", next + offset);
                match adapter.item_search(&candidate) {
                    Ok(found) if found.is_empty() => return Ok(Some(candidate)),
                    Err(_) => return Ok(Some(local)),
                    _ => {}
                }
            }
        }
        Ok(Some(local))
    }

    /// Propose the house SKU for an item type, or the configured legacy prefix proposal.
    pub fn propose_sku(
        &self,
        item_type: &str,
        sku_prefix: Option<&str>,
        supplier: &dyn Fn(&str) -> Option<bool>,
    ) -> Result<Option<String>> {
        let Some(prefix) = house_prefix(item_type) else {
            return self.next_sku(sku_prefix);
        };
        let date = chrono::DateTime::from_timestamp_millis(self.clock.now_ms())
            .ok_or_else(|| Error::InvalidValue("invalid SKU date".into()))?
            .with_timezone(&chrono::Local)
            .date_naive();
        let day = day_code(date);
        let mut largest = 0;
        self.store.transaction(&mut |tx| {
            for variant in ascii_case_variants(prefix) {
                for item in tx.items_by_sku_range(&format!("{variant}0"), &format!("{variant}:"))? {
                    if let Some(n) = house_number(&item.sku, prefix, &day) {
                        largest = largest.max(n);
                    }
                }
            }
            Ok(())
        })?;
        let first = largest
            .checked_add(1)
            .ok_or_else(|| Error::InvalidValue("SKU sequence exhausted".into()))?;
        let mut ask_shop = self.commerce.is_some();
        for offset in 0..CANDIDATES {
            let n = first
                .checked_add(offset)
                .ok_or_else(|| Error::InvalidValue("SKU sequence exhausted".into()))?;
            let candidate = house_sku(prefix, n, &day);
            if ask_shop {
                match self
                    .commerce
                    .expect("shop configured")
                    .item_search(&candidate)
                {
                    Ok(found) if !found.is_empty() => continue,
                    Err(_) => ask_shop = false,
                    _ => {}
                }
            }
            match supplier(&candidate) {
                Some(true) => continue,
                None | Some(false) => {}
            }
            return Ok(Some(candidate));
        }
        Ok(Some(house_sku(prefix, first, &day)))
    }

    fn check_shop_sku(&self, sku: &str, item_id: Option<i64>) -> Result<()> {
        let Some(adapter) = self.commerce else {
            return Ok(());
        };
        let Ok(found) = adapter.item_search(sku) else {
            return Ok(());
        };
        let own = item_id
            .and_then(|id| self.store.item_link(id, "shopify").ok().flatten())
            .map(|link| link.external_id);
        if found
            .iter()
            .any(|hit| Some(&hit.external_id) != own.as_ref())
        {
            return Err(Error::SkuInShop { sku: sku.into() });
        }
        Ok(())
    }

    pub fn adopt(&self, external_id: &str) -> Result<Item> {
        let adapter = self.commerce.ok_or(Error::NoIntegration)?;
        let hit = adapter.item_get(external_id)?;
        let sku = hit
            .sku
            .ok_or_else(|| Error::InvalidValue("shop item has no SKU".into()))?;
        let key = folder_key(&sku)?;
        let mut id = 0;
        let at = now_ms(self.clock);
        self.store.transaction(&mut |tx| {
            Self::collision(tx, None, &sku, &key)?;
            id = tx.insert_item(NewItem {
                sku: &sku,
                folder_key: &key,
                barcode: hit.barcode.as_deref(),
                item_type: hit.item_type.as_deref().unwrap_or(""),
                title: &hit.title,
                origin: "linked",
                at,
            })?;
            tx.insert_item_link(id, "shopify", external_id, None)?;
            // A29: the title came from the shop, so it is the shop's (its title base), not one
            // the photographer typed; a form refresh would record the same base.
            if !hit.title.trim().is_empty() {
                tx.set_item_title_base(id, "shopify", &hit.title)?;
            }
            Ok(())
        })?;
        if let Some(item_type) = hit.item_type.as_deref() {
            self.store.set_item_type_base(id, "shopify", item_type)?;
        }
        self.store.item(id)
    }

    fn collision(tx: &dyn StoreTx, item_id: Option<i64>, sku: &str, key: &str) -> Result<()> {
        // CR32: only the items that can match are read. A SKU whose folder key equals `key`
        // starts, ASCII-lower-cased, with the part of `key` before its first `_` (the characters
        // `folder_key` keeps are kept as they are; a leading `-` may stand for another one).
        let lower = key.to_ascii_lowercase();
        let fixed: String = if lower.starts_with('-') {
            String::new()
        } else {
            lower.chars().take_while(|c| *c != '_').collect()
        };
        let upper = match fixed.chars().last() {
            Some(last) => {
                let mut upper: String = fixed.chars().take(fixed.chars().count() - 1).collect();
                upper.push(char::from_u32(last as u32 + 1).unwrap_or(char::MAX));
                upper
            }
            None => char::MAX.to_string(),
        };
        for other in tx.items_colliding(sku, key, &fixed, &upper)? {
            if Some(other.id) == item_id {
                continue;
            }
            if other.sku == sku
                || other.folder_key.eq_ignore_ascii_case(key)
                || folder_key(&other.sku)?.eq_ignore_ascii_case(key)
            {
                return Err(Error::SkuCollision {
                    existing_sku: other.sku,
                });
            }
        }
        Ok(())
    }

    pub fn create_local(
        &self,
        sku: &str,
        title: &str,
        item_type: &str,
        barcode: Option<&str>,
    ) -> Result<(Item, SessionDto)> {
        let key = folder_key(sku)?;
        self.check_shop_sku(sku, None)?;
        let at = now_ms(self.clock);
        let mut item_id = 0;
        let mut session_id = 0;
        self.store.transaction(&mut |tx| {
            Self::collision(tx, None, sku, &key)?;
            item_id = tx.insert_item(NewItem {
                sku,
                folder_key: &key,
                barcode,
                item_type,
                title,
                origin: "local",
                at,
            })?;
            session_id = tx.insert_session(item_id, at)?;
            crate::services::attributes::prefill_defaults(tx, item_id, item_type, at)?;
            Ok(())
        })?;
        Ok((self.store.item(item_id)?, self.store.session(session_id)?))
    }

    pub fn item_types(&self) -> Result<Vec<String>> {
        self.commerce.ok_or(Error::NoIntegration)?.item_types()
    }

    pub fn set_type(&self, item_id: i64, item_type: &str) -> Result<Item> {
        let at = now_ms(self.clock);
        self.store.transaction(&mut |tx| {
            let item = tx.item(item_id)?;
            if item.item_type != item_type {
                for value in tx.attribute_values(item_id)? {
                    if value.provenance == Provenance::Default {
                        tx.delete_attribute_value(item_id, &value.key)?;
                    }
                }
                tx.update_item_type(item_id, item_type, at)?;
                crate::services::attributes::prefill_defaults(tx, item_id, item_type, at)?;
            }
            Ok(())
        })?;
        self.store.item(item_id)
    }

    pub fn refresh(&self, item_id: i64) -> Result<Item> {
        if let Some(link) = self.store.item_link(item_id, "shopify")? {
            let remote = self
                .commerce
                .ok_or(Error::NoIntegration)?
                .item_get(&link.external_id)?;
            if let Some(item_type) = remote.item_type {
                let local = self.store.item(item_id)?;
                if link
                    .item_type_base
                    .as_deref()
                    .is_none_or(|base| base == local.item_type)
                {
                    self.set_type(item_id, &item_type)?;
                }
                self.store
                    .set_item_type_base(item_id, "shopify", &item_type)?;
            }
        }
        self.store.item(item_id)
    }

    pub fn link(
        &self,
        item_id: i64,
        integration: &str,
        external_id: &str,
        external_url: Option<&str>,
    ) -> Result<()> {
        self.store.transaction(&mut |tx| {
            tx.item(item_id)?;
            tx.insert_item_link(item_id, integration, external_id, external_url)
        })
    }

    pub fn update_identity(
        &self,
        item_id: i64,
        sku: Option<&str>,
        barcode: Option<&str>,
    ) -> Result<Item> {
        let at = now_ms(self.clock);
        if let Some(next) = sku {
            self.check_shop_sku(next, Some(item_id))?;
        }
        self.store.transaction(&mut |tx| {
            let old = tx.item(item_id)?;
            let next_sku = sku.unwrap_or(&old.sku);
            let proposed_key = folder_key(next_sku)?;
            Self::collision(tx, Some(item_id), next_sku, &proposed_key)?;
            // 05B MC-22 amended: a first photo row or a committed camera delivery freezes it.
            let stored_key = if tx.item_folder_key_frozen(item_id)? {
                old.folder_key
            } else {
                proposed_key
            };
            tx.update_item_identity(
                item_id,
                next_sku,
                &stored_key,
                barcode
                    .map(str::trim)
                    .or(old.barcode.as_deref())
                    .filter(|v| !v.is_empty()),
                at,
            )
        })?;
        self.store.item(item_id)
    }
}

fn ascii_case_variants(prefix: &str) -> Vec<String> {
    let mut variants = vec![String::new()];
    for c in prefix.chars() {
        if c.is_ascii_alphabetic() {
            let mut other = variants.clone();
            for v in &mut variants {
                v.push(c.to_ascii_lowercase());
            }
            for v in &mut other {
                v.push(c.to_ascii_uppercase());
            }
            variants.extend(other);
        } else {
            for v in &mut variants {
                v.push(c);
            }
        }
    }
    variants
}
