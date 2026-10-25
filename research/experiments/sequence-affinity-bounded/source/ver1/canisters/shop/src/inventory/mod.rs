//! Inventory owns its memory; its attachment path is irrelevant to this service.
pub mod memory;
use self::memory::current as Mem;
use cdk_rsx_store::binding::{Access, Memory, MutAccess};
use cdk_rsx_store::codec::BoundedString;
use cdk_rsx_store::collections::{blob::Blob, cell::Cell};
use cdk_rsx_store::{Bindings, Error, Result};
const MAX_LISTINGS: u64 = 1_000;
const MAX_DESCRIPTION: usize = 16 * 1024;

#[derive(Bindings)]
pub struct Inventory {
    memory: Memory<Mem::InventoryRoot>,
}
#[derive(Debug, PartialEq, Eq)]
pub struct ListingView {
    pub id: u64,
    pub name: String,
    pub price: u64,
    pub available: u32,
    pub description_bytes: u64,
    pub featured: bool,
}
impl<A: Access> InventoryView<'_, A> {
    pub fn listing(&self, id: u64) -> Result<Option<ListingView>> {
        let mem = self.memory;
        let Some(listing) = mem.listings()?.get(&id)? else {
            return Ok(None);
        };
        let stock = mem.bind(listing.control).get()?;
        Ok(Some(ListingView {
            id,
            name: listing.name.into_string(),
            price: stock.price,
            available: stock.available,
            description_bytes: mem.bind(listing.description).len()?,
            #[cfg(feature = "revision-two")]
            featured: listing.featured,
            #[cfg(not(feature = "revision-two"))]
            featured: false,
        }))
    }
    pub fn description(&self, id: u64, offset: u64, out: &mut [u8]) -> Result<usize> {
        let mem = self.memory;
        let listing = mem.listings()?.get(&id)?.ok_or(Error::NotFound)?;
        mem.bind(listing.description).read_range(offset, out)
    }
}
impl<A: MutAccess> InventoryView<'_, A> {
    /// Request bounded owner-graph reclamation, including disposed inventory entries.
    pub fn reclaim(&self, budget: usize) -> Result<usize> {
        self.memory.reclaim(budget)
    }
    pub fn add(
        &self,
        id: u64,
        name: &str,
        price: u64,
        available: u32,
        description: &[u8],
    ) -> Result<()> {
        let name = BoundedString::new(name)?;
        if price == 0 || description.len() > MAX_DESCRIPTION {
            return Err(Error::InvalidInput("invalid price or description size"));
        }
        let mem = self.memory;
        let listings = mem.listings()?;
        if listings.contains_key(&id)? {
            return Err(Error::AlreadyExists);
        }
        if listings.len()? >= MAX_LISTINGS {
            return Err(Error::Capacity);
        }
        let listing = mem.create(|tx| {
            Ok(Mem::Listing {
                name,
                control: Cell::new(
                    tx,
                    Mem::Stock {
                        price,
                        available,
                        #[cfg(feature = "revision-two")]
                        reserved: 0,
                    },
                )?,
                description: Blob::new(tx, description)?,
                #[cfg(feature = "revision-two")]
                featured: false,
            })
        })?;
        listings.put(id, listing)
    }
    pub fn set_price(&self, id: u64, price: u64) -> Result<()> {
        if price == 0 {
            return Err(Error::InvalidInput("price must be positive"));
        }
        let mem = self.memory;
        let listing = mem.listings()?.get(&id)?.ok_or(Error::NotFound)?;
        mem.bind(listing.control).edit(|stock| {
            stock.price = price;
            Ok(())
        })
    }
    pub fn set_featured(&self, id: u64, featured: bool) -> Result<()> {
        #[cfg(not(feature = "revision-two"))]
        {
            let _ = (id, featured);
            Err(Error::InvalidInput(
                "featured listings require shop memory V2",
            ))
        }
        #[cfg(feature = "revision-two")]
        {
            let listings = self.memory.listings()?;
            let mut listing = listings.get(&id)?.ok_or(Error::NotFound)?;
            listing.featured = featured;
            listings.put(id, listing)
        }
    }
    pub fn reserve(&self, id: u64, count: u32) -> Result<()> {
        if count == 0 {
            return Err(Error::InvalidInput("reservation must be positive"));
        }
        let mem = self.memory;
        let listing = mem.listings()?.get(&id)?.ok_or(Error::NotFound)?;
        mem.bind(listing.control).edit(|stock| {
            stock.available = stock.available.checked_sub(count).ok_or(Error::Capacity)?;
            #[cfg(feature = "revision-two")]
            {
                stock.reserved = stock.reserved.checked_add(count).ok_or(Error::Capacity)?;
            }
            Ok(())
        })
    }
    pub fn remove(&self, id: u64) -> Result<bool> {
        self.memory.listings()?.remove(&id)
    }
}

#[cfg(all(test, feature = "revision-two"))]
mod tests;
