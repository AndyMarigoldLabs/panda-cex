use std::collections::HashMap;
use std::hash::{BuildHasher, Hasher};

use rkyv::{Archive, Deserialize as RkyvDeserialize, Serialize as RkyvSerialize};

use crate::types::{
    AccountId, BookLevel, CommandId, OrderId, Price, Quantity, Side, TimeInForce, Timestamp,
};

const CHUNK_SIZE: usize = 1024;
const BITMAP_WORDS: usize = CHUNK_SIZE / 64;
const NULL_INDEX: u32 = u32::MAX;
const ARENA_GROWTH: u32 = 1024;
const DEFAULT_ARENA_CAPACITY: u32 = 65_536;

type OrderHandle = u32;

#[derive(Debug, Clone)]
pub struct Order {
    pub order_id: OrderId,
    pub account_id: AccountId,
    pub side: Side,
    pub price: Price,
    pub original_qty: Quantity,
    pub remaining_qty: Quantity,
    pub time_in_force: TimeInForce,
    pub timestamp: Timestamp,
    pub expire_at: Option<Timestamp>,
    pub origin_command_id: CommandId,
    pub origin_command_seq: u64,
    pub next_event_index: u32,
    pub(crate) prev_idx: OrderHandle,
    pub(crate) next_idx: OrderHandle,
}

impl Order {
    pub fn filled_qty(&self) -> Quantity {
        self.original_qty.saturating_sub(self.remaining_qty)
    }

    fn from_parts(core: OrderCore, meta: OrderMeta) -> Self {
        Self {
            order_id: core.order_id,
            account_id: core.account_id,
            side: core.side,
            price: core.price,
            original_qty: meta.original_qty,
            remaining_qty: core.remaining_qty,
            time_in_force: meta.time_in_force,
            timestamp: meta.timestamp,
            expire_at: meta.expire_at,
            origin_command_id: meta.origin_command_id,
            origin_command_seq: meta.origin_command_seq,
            next_event_index: meta.next_event_index,
            prev_idx: core.prev_idx,
            next_idx: core.next_idx,
        }
    }
}

#[derive(Debug, Clone)]
struct OrderCore {
    order_id: OrderId,
    account_id: AccountId,
    side: Side,
    price: Price,
    remaining_qty: Quantity,
    prev_idx: OrderHandle,
    next_idx: OrderHandle,
}

impl OrderCore {
    fn from_order(order: &Order) -> Self {
        Self {
            order_id: order.order_id,
            account_id: order.account_id,
            side: order.side,
            price: order.price,
            remaining_qty: order.remaining_qty,
            prev_idx: order.prev_idx,
            next_idx: order.next_idx,
        }
    }
}

#[derive(Debug, Clone)]
struct OrderMeta {
    original_qty: Quantity,
    time_in_force: TimeInForce,
    timestamp: Timestamp,
    expire_at: Option<Timestamp>,
    origin_command_id: CommandId,
    origin_command_seq: u64,
    next_event_index: u32,
}

impl OrderMeta {
    fn from_order(order: &Order) -> Self {
        Self {
            original_qty: order.original_qty,
            time_in_force: order.time_in_force,
            timestamp: order.timestamp,
            expire_at: order.expire_at,
            origin_command_id: order.origin_command_id,
            origin_command_seq: order.origin_command_seq,
            next_event_index: order.next_event_index,
        }
    }
}

#[derive(Debug, Clone)]
enum Slot {
    Occupied(OrderCore),
    Vacant { next_free: OrderHandle },
}

#[derive(Debug, Clone)]
struct OrderArena {
    slots: Vec<Slot>,
    meta: Vec<Option<OrderMeta>>,
    next_free: OrderHandle,
}

impl OrderArena {
    fn with_capacity(capacity: u32) -> Self {
        let mut arena = Self {
            slots: Vec::new(),
            meta: Vec::new(),
            next_free: NULL_INDEX,
        };
        arena.reserve(capacity);
        arena
    }

    fn reserve(&mut self, additional: u32) {
        if additional == 0 {
            return;
        }
        let start = self.slots.len() as u32;
        let new_len = start.saturating_add(additional);
        if new_len < start {
            return;
        }
        for i in start..new_len {
            let next_free = if i + 1 < new_len { i + 1 } else { self.next_free };
            self.slots.push(Slot::Vacant { next_free });
            self.meta.push(None);
        }
        self.next_free = start;
    }

    fn insert(&mut self, order: Order) -> OrderHandle {
        if self.next_free == NULL_INDEX {
            self.reserve(ARENA_GROWTH);
        }
        let idx = self.next_free;
        let core = OrderCore::from_order(&order);
        let meta = OrderMeta::from_order(&order);
        let slot = std::mem::replace(&mut self.slots[idx as usize], Slot::Occupied(core));
        if let Some(slot_meta) = self.meta.get_mut(idx as usize) {
            *slot_meta = Some(meta);
        }
        match slot {
            Slot::Vacant { next_free } => {
                self.next_free = next_free;
                idx
            }
            Slot::Occupied(_) => {
                self.next_free = NULL_INDEX;
                idx
            }
        }
    }

    fn get(&self, handle: OrderHandle) -> Option<&OrderCore> {
        match self.slots.get(handle as usize)? {
            Slot::Occupied(order) => Some(order),
            Slot::Vacant { .. } => None,
        }
    }

    fn get_mut(&mut self, handle: OrderHandle) -> Option<&mut OrderCore> {
        match self.slots.get_mut(handle as usize)? {
            Slot::Occupied(order) => Some(order),
            Slot::Vacant { .. } => None,
        }
    }

    fn meta(&self, handle: OrderHandle) -> Option<&OrderMeta> {
        self.meta.get(handle as usize)?.as_ref()
    }

    fn meta_mut(&mut self, handle: OrderHandle) -> Option<&mut OrderMeta> {
        self.meta.get_mut(handle as usize)?.as_mut()
    }

    fn get_full(&self, handle: OrderHandle) -> Option<Order> {
        let core = self.get(handle)?;
        let meta = self.meta(handle)?;
        Some(Order::from_parts(core.clone(), meta.clone()))
    }

    fn remove(&mut self, handle: OrderHandle) -> Option<Order> {
        if handle as usize >= self.slots.len() {
            return None;
        }
        let slot = std::mem::replace(
            &mut self.slots[handle as usize],
            Slot::Vacant {
                next_free: self.next_free,
            },
        );
        match slot {
            Slot::Occupied(order) => {
                let meta = self.meta.get_mut(handle as usize)?.take()?;
                self.next_free = handle;
                Some(Order::from_parts(order, meta))
            }
            Slot::Vacant { .. } => {
                self.slots[handle as usize] = slot;
                None
            }
        }
    }

    fn iter(&self) -> impl Iterator<Item = &OrderCore> {
        self.slots.iter().filter_map(|slot| match slot {
            Slot::Occupied(order) => Some(order),
            Slot::Vacant { .. } => None,
        })
    }

    fn iter_full(&self) -> impl Iterator<Item = Order> + '_ {
        self.slots
            .iter()
            .enumerate()
            .filter_map(|(idx, slot)| match slot {
                Slot::Occupied(core) => self
                    .meta
                    .get(idx)
                    .and_then(|meta| meta.as_ref())
                    .map(|meta| Order::from_parts(core.clone(), meta.clone())),
                Slot::Vacant { .. } => None,
            })
    }
}

#[derive(Debug, Default, Clone)]
struct OrderMap {
    inner: HashMap<OrderId, OrderHandle, NoHashBuildHasher>,
}

impl OrderMap {
    fn with_capacity(capacity: usize) -> Self {
        Self {
            inner: HashMap::with_capacity_and_hasher(capacity, NoHashBuildHasher),
        }
    }

    fn insert(&mut self, order_id: OrderId, handle: OrderHandle) -> bool {
        self.inner.insert(order_id, handle).is_none()
    }

    fn get(&self, order_id: &OrderId) -> Option<OrderHandle> {
        self.inner.get(order_id).copied()
    }

    fn remove(&mut self, order_id: &OrderId) -> Option<OrderHandle> {
        self.inner.remove(order_id)
    }
}

#[derive(Debug, Clone)]
enum OrderIndex {
    Dense { base: OrderId, slots: Vec<Option<OrderHandle>> },
    Sparse(OrderMap),
}

impl OrderIndex {
    fn sparse(capacity: usize) -> Self {
        Self::Sparse(OrderMap::with_capacity(capacity))
    }

    fn dense(base: OrderId, len: usize) -> Self {
        let len = len.max(1);
        Self::Dense {
            base,
            slots: vec![None; len],
        }
    }

    fn dense_range(&self) -> Option<(OrderId, usize)> {
        match self {
            Self::Dense { base, slots } => Some((*base, slots.len())),
            Self::Sparse(_) => None,
        }
    }

    fn index_for(&self, order_id: OrderId) -> Option<usize> {
        match self {
            Self::Dense { base, slots } => {
                let offset = order_id.checked_sub(*base)?;
                let idx = usize::try_from(offset).ok()?;
                if idx < slots.len() {
                    Some(idx)
                } else {
                    None
                }
            }
            Self::Sparse(_) => None,
        }
    }

    fn insert(&mut self, order_id: OrderId, handle: OrderHandle) -> bool {
        match self {
            Self::Dense { base, slots } => {
                let idx = match order_id.checked_sub(*base) {
                    Some(offset) => usize::try_from(offset).ok(),
                    None => None,
                };
                let idx = match idx {
                    Some(idx) if idx < slots.len() => idx,
                    _ => return false,
                };
                if slots[idx].is_some() {
                    return false;
                }
                slots[idx] = Some(handle);
                true
            }
            Self::Sparse(map) => map.insert(order_id, handle),
        }
    }

    fn get(&self, order_id: &OrderId) -> Option<OrderHandle> {
        match self {
            Self::Dense { base, slots } => {
                let idx = order_id.checked_sub(*base)?;
                let idx = usize::try_from(idx).ok()?;
                slots.get(idx).and_then(|handle| *handle)
            }
            Self::Sparse(map) => map.get(order_id),
        }
    }

    fn remove(&mut self, order_id: &OrderId) -> Option<OrderHandle> {
        match self {
            Self::Dense { base, slots } => {
                let idx = order_id.checked_sub(*base)?;
                let idx = usize::try_from(idx).ok()?;
                if idx >= slots.len() {
                    return None;
                }
                slots[idx].take()
            }
            Self::Sparse(map) => map.remove(order_id),
        }
    }

    fn entries(&self) -> Vec<OrderMapEntry> {
        match self {
            Self::Dense { base, slots } => slots
                .iter()
                .enumerate()
                .filter_map(|(idx, handle)| {
                    handle.map(|handle| OrderMapEntry {
                        order_id: base.saturating_add(idx as u64),
                        handle,
                    })
                })
                .collect(),
            Self::Sparse(map) => map
                .inner
                .iter()
                .map(|(order_id, handle)| OrderMapEntry {
                    order_id: *order_id,
                    handle: *handle,
                })
                .collect(),
        }
    }
}

#[derive(Default, Clone)]
struct NoHashBuildHasher;

impl BuildHasher for NoHashBuildHasher {
    type Hasher = NoHashHasher;

    fn build_hasher(&self) -> Self::Hasher {
        NoHashHasher::default()
    }
}

#[derive(Default)]
struct NoHashHasher {
    state: u64,
}

impl Hasher for NoHashHasher {
    fn write(&mut self, bytes: &[u8]) {
        self.state = hash_bytes(bytes);
    }

    fn write_u32(&mut self, i: u32) {
        self.state = i as u64;
    }

    fn write_u64(&mut self, i: u64) {
        self.state = i;
    }

    fn finish(&self) -> u64 {
        self.state
    }
}

fn hash_bytes(bytes: &[u8]) -> u64 {
    const FNV_OFFSET: u64 = 14695981039346656037;
    const FNV_PRIME: u64 = 1099511628211;

    let mut hash = FNV_OFFSET;
    for byte in bytes {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}

#[derive(Debug, Clone)]
struct PriceLevel {
    price: Price,
    head_idx: OrderHandle,
    tail_idx: OrderHandle,
    total_qty: Quantity,
    order_count: u32,
}

impl PriceLevel {
    fn new(price: Price) -> Self {
        Self {
            price,
            head_idx: NULL_INDEX,
            tail_idx: NULL_INDEX,
            total_qty: 0,
            order_count: 0,
        }
    }

    fn is_empty(&self) -> bool {
        self.order_count == 0
    }

    fn push_back(&mut self, arena: &mut OrderArena, handle: OrderHandle) {
        let tail_idx = self.tail_idx;
        let remaining_qty = match arena.get_mut(handle) {
            Some(order) => {
                order.prev_idx = tail_idx;
                order.next_idx = NULL_INDEX;
                order.remaining_qty
            }
            None => return,
        };

        if tail_idx != NULL_INDEX {
            if let Some(tail) = arena.get_mut(tail_idx) {
                tail.next_idx = handle;
            }
        } else {
            self.head_idx = handle;
        }
        self.tail_idx = handle;
        self.total_qty = self.total_qty.saturating_add(remaining_qty);
        self.order_count = self.order_count.saturating_add(1);
    }

    fn pop_front(&mut self, arena: &mut OrderArena) -> Option<OrderHandle> {
        let head = self.head_idx;
        if head == NULL_INDEX {
            return None;
        }

        let next = arena.get(head).map(|order| order.next_idx).unwrap_or(NULL_INDEX);
        self.head_idx = next;
        if next != NULL_INDEX {
            if let Some(next_order) = arena.get_mut(next) {
                next_order.prev_idx = NULL_INDEX;
            }
        } else {
            self.tail_idx = NULL_INDEX;
        }

        if let Some(order) = arena.get_mut(head) {
            order.prev_idx = NULL_INDEX;
            order.next_idx = NULL_INDEX;
            self.total_qty = self.total_qty.saturating_sub(order.remaining_qty);
            self.order_count = self.order_count.saturating_sub(1);
        }

        Some(head)
    }

    fn unlink(&mut self, arena: &mut OrderArena, handle: OrderHandle) -> bool {
        let (prev, next, qty) = match arena.get(handle) {
            Some(order) => (order.prev_idx, order.next_idx, order.remaining_qty),
            None => return false,
        };

        if prev != NULL_INDEX {
            if let Some(prev_order) = arena.get_mut(prev) {
                prev_order.next_idx = next;
            }
        } else {
            self.head_idx = next;
        }

        if next != NULL_INDEX {
            if let Some(next_order) = arena.get_mut(next) {
                next_order.prev_idx = prev;
            }
        } else {
            self.tail_idx = prev;
        }

        if let Some(order) = arena.get_mut(handle) {
            order.prev_idx = NULL_INDEX;
            order.next_idx = NULL_INDEX;
        }

        self.total_qty = self.total_qty.saturating_sub(qty);
        self.order_count = self.order_count.saturating_sub(1);
        true
    }
}

#[derive(Debug, Clone)]
struct PriceChunk {
    base_price: Price,
    bitmap: [u64; BITMAP_WORDS],
    levels: [Option<PriceLevel>; CHUNK_SIZE],
}

impl PriceChunk {
    fn new(chunk_id: u32) -> Self {
        let base_price = (chunk_id as Price) * CHUNK_SIZE as Price;
        Self {
            base_price,
            bitmap: [0; BITMAP_WORDS],
            levels: std::array::from_fn(|_| None),
        }
    }

    fn is_empty(&self) -> bool {
        self.bitmap.iter().all(|word| *word == 0)
    }

    fn set_bit(&mut self, tick: usize) {
        let word = tick / 64;
        let bit = tick % 64;
        self.bitmap[word] |= 1u64 << bit;
    }

    fn clear_bit(&mut self, tick: usize) {
        let word = tick / 64;
        let bit = tick % 64;
        self.bitmap[word] &= !(1u64 << bit);
    }

    fn find_lowest_tick(&self) -> Option<usize> {
        for (word_idx, &word) in self.bitmap.iter().enumerate() {
            if word != 0 {
                return Some(word_idx * 64 + lsb_index(word) as usize);
            }
        }
        None
    }

    fn find_highest_tick(&self) -> Option<usize> {
        for (word_idx, &word) in self.bitmap.iter().enumerate().rev() {
            if word != 0 {
                return Some(word_idx * 64 + msb_index(word) as usize);
            }
        }
        None
    }

    fn find_lower_tick(&self, tick: usize) -> Option<usize> {
        let word_idx = tick / 64;
        let bit_idx = tick % 64;
        let mut word = self.bitmap[word_idx];
        if bit_idx > 0 {
            word &= (1u64 << bit_idx) - 1;
        } else {
            word = 0;
        }
        if word != 0 {
            return Some(word_idx * 64 + msb_index(word) as usize);
        }
        for idx in (0..word_idx).rev() {
            let word = self.bitmap[idx];
            if word != 0 {
                return Some(idx * 64 + msb_index(word) as usize);
            }
        }
        None
    }

    fn find_higher_tick(&self, tick: usize) -> Option<usize> {
        let word_idx = tick / 64;
        let bit_idx = tick % 64;
        let mut word = self.bitmap[word_idx];
        if bit_idx < 63 {
            word &= !0u64 << (bit_idx + 1);
        } else {
            word = 0;
        }
        if word != 0 {
            return Some(word_idx * 64 + lsb_index(word) as usize);
        }
        for idx in (word_idx + 1)..BITMAP_WORDS {
            let word = self.bitmap[idx];
            if word != 0 {
                return Some(idx * 64 + lsb_index(word) as usize);
            }
        }
        None
    }
}

#[derive(Debug, Clone)]
struct BookSide {
    side: Side,
    chunks: HashMap<u32, PriceChunk, NoHashBuildHasher>,
    chunk_bitmap: Vec<u64>,
    best_price: Option<Price>,
}

impl BookSide {
    fn new(side: Side) -> Self {
        Self {
            side,
            chunks: HashMap::with_hasher(NoHashBuildHasher),
            chunk_bitmap: Vec::new(),
            best_price: None,
        }
    }

    fn level(&self, price: Price) -> Option<&PriceLevel> {
        let (chunk_id, tick) = chunk_index(price);
        self.chunks
            .get(&chunk_id)
            .and_then(|chunk| chunk.levels.get(tick))
            .and_then(|level| level.as_ref())
    }

    fn level_mut(&mut self, price: Price) -> Option<&mut PriceLevel> {
        let (chunk_id, tick) = chunk_index(price);
        self.chunks
            .get_mut(&chunk_id)
            .and_then(|chunk| chunk.levels.get_mut(tick))
            .and_then(|level| level.as_mut())
    }

    fn insert(&mut self, price: Price, arena: &mut OrderArena, handle: OrderHandle) {
        let (chunk_id, tick) = chunk_index(price);
        let mut set_chunk_bit = false;
        {
            let chunk = self
                .chunks
                .entry(chunk_id)
                .or_insert_with(|| PriceChunk::new(chunk_id));
            let was_empty = chunk.is_empty();
            if chunk.levels[tick].is_none() {
                chunk.levels[tick] = Some(PriceLevel::new(price));
                chunk.set_bit(tick);
                if was_empty {
                    set_chunk_bit = true;
                }
            }
            if let Some(level) = chunk.levels[tick].as_mut() {
                level.push_back(arena, handle);
            }
        }
        if set_chunk_bit {
            self.set_chunk_bit(chunk_id);
        }
        self.update_best_on_insert(price);
    }

    fn remove_level_if_empty(&mut self, price: Price) {
        let empty = self.level(price).map_or(true, |level| level.is_empty());
        if empty {
            self.remove_level(price);
        }
    }

    fn remove_level(&mut self, price: Price) {
        let (chunk_id, tick) = chunk_index(price);
        let mut remove_chunk = false;
        if let Some(chunk) = self.chunks.get_mut(&chunk_id) {
            chunk.levels[tick] = None;
            chunk.clear_bit(tick);
            if chunk.is_empty() {
                remove_chunk = true;
            }
        }
        if remove_chunk {
            self.chunks.remove(&chunk_id);
            self.clear_chunk_bit(chunk_id);
        }
        if self.best_price == Some(price) {
            self.best_price = self.find_next_best(price);
        }
    }

    fn best_price(&mut self) -> Option<Price> {
        if self.best_price.is_none() {
            self.best_price = self.find_best_price();
        }
        self.best_price
    }

    fn update_best_on_insert(&mut self, price: Price) {
        match self.best_price {
            None => self.best_price = Some(price),
            Some(best) => {
                if self.is_better(price, best) {
                    self.best_price = Some(price);
                }
            }
        }
    }

    fn is_better(&self, price: Price, best: Price) -> bool {
        match self.side {
            Side::Buy => price > best,
            Side::Sell => price < best,
        }
    }

    fn find_best_price(&self) -> Option<Price> {
        let chunk_id = match self.side {
            Side::Buy => self.find_highest_chunk()?,
            Side::Sell => self.find_lowest_chunk()?,
        };
        let chunk = self.chunks.get(&chunk_id)?;
        let tick = match self.side {
            Side::Buy => chunk.find_highest_tick()?,
            Side::Sell => chunk.find_lowest_tick()?,
        };
        Some(chunk.base_price + tick as Price)
    }

    fn find_next_best(&self, price: Price) -> Option<Price> {
        let (chunk_id, tick) = chunk_index(price);
        match self.side {
            Side::Buy => {
                if let Some(chunk) = self.chunks.get(&chunk_id) {
                    if let Some(next_tick) = chunk.find_lower_tick(tick) {
                        return Some(chunk.base_price + next_tick as Price);
                    }
                }
                let next_chunk_id = self.find_prev_chunk(chunk_id)?;
                let chunk = self.chunks.get(&next_chunk_id)?;
                let tick = chunk.find_highest_tick()?;
                Some(chunk.base_price + tick as Price)
            }
            Side::Sell => {
                if let Some(chunk) = self.chunks.get(&chunk_id) {
                    if let Some(next_tick) = chunk.find_higher_tick(tick) {
                        return Some(chunk.base_price + next_tick as Price);
                    }
                }
                let next_chunk_id = self.find_next_chunk(chunk_id)?;
                let chunk = self.chunks.get(&next_chunk_id)?;
                let tick = chunk.find_lowest_tick()?;
                Some(chunk.base_price + tick as Price)
            }
        }
    }

    fn snapshot(&self, depth: Option<usize>) -> Vec<BookLevel> {
        let mut output = Vec::new();
        let mut remaining = depth.unwrap_or(usize::MAX);

        match self.side {
            Side::Buy => {
                for (word_idx, &word) in self.chunk_bitmap.iter().enumerate().rev() {
                    if word == 0 {
                        continue;
                    }
                    let mut mask = word;
                    while mask != 0 {
                        let bit = msb_index(mask) as usize;
                        let chunk_id = (word_idx * 64 + bit) as u32;
                        if let Some(chunk) = self.chunks.get(&chunk_id) {
                            for (bitmap_idx, &bitmap) in chunk.bitmap.iter().enumerate().rev() {
                                let mut local = bitmap;
                                while local != 0 {
                                    let tick = msb_index(local) as usize;
                                    let level_idx = bitmap_idx * 64 + tick;
                                    if let Some(level) = &chunk.levels[level_idx] {
                                        output.push(BookLevel {
                                            price: level.price,
                                            total_qty: level.total_qty,
                                            order_count: level.order_count as usize,
                                        });
                                        remaining = remaining.saturating_sub(1);
                                        if remaining == 0 {
                                            return output;
                                        }
                                    }
                                    local &= !(1u64 << tick);
                                }
                            }
                        }
                        mask &= !(1u64 << bit);
                    }
                }
            }
            Side::Sell => {
                for (word_idx, &word) in self.chunk_bitmap.iter().enumerate() {
                    if word == 0 {
                        continue;
                    }
                    let mut mask = word;
                    while mask != 0 {
                        let bit = lsb_index(mask) as usize;
                        let chunk_id = (word_idx * 64 + bit) as u32;
                        if let Some(chunk) = self.chunks.get(&chunk_id) {
                            for (bitmap_idx, &bitmap) in chunk.bitmap.iter().enumerate() {
                                let mut local = bitmap;
                                while local != 0 {
                                    let tick = lsb_index(local) as usize;
                                    let level_idx = bitmap_idx * 64 + tick;
                                    if let Some(level) = &chunk.levels[level_idx] {
                                        output.push(BookLevel {
                                            price: level.price,
                                            total_qty: level.total_qty,
                                            order_count: level.order_count as usize,
                                        });
                                        remaining = remaining.saturating_sub(1);
                                        if remaining == 0 {
                                            return output;
                                        }
                                    }
                                    local &= local - 1;
                                }
                            }
                        }
                        mask &= mask - 1;
                    }
                }
            }
        }

        output
    }

    fn set_chunk_bit(&mut self, chunk_id: u32) {
        let idx = chunk_id as usize;
        let word = idx / 64;
        let bit = idx % 64;
        if self.chunk_bitmap.len() <= word {
            self.chunk_bitmap.resize(word + 1, 0);
        }
        self.chunk_bitmap[word] |= 1u64 << bit;
    }

    fn clear_chunk_bit(&mut self, chunk_id: u32) {
        let idx = chunk_id as usize;
        let word = idx / 64;
        let bit = idx % 64;
        if word >= self.chunk_bitmap.len() {
            return;
        }
        self.chunk_bitmap[word] &= !(1u64 << bit);
        while self.chunk_bitmap.last().map_or(false, |value| *value == 0) {
            self.chunk_bitmap.pop();
        }
    }

    fn find_lowest_chunk(&self) -> Option<u32> {
        for (word_idx, &word) in self.chunk_bitmap.iter().enumerate() {
            if word != 0 {
                let bit = lsb_index(word) as usize;
                return Some((word_idx * 64 + bit) as u32);
            }
        }
        None
    }

    fn find_highest_chunk(&self) -> Option<u32> {
        for (word_idx, &word) in self.chunk_bitmap.iter().enumerate().rev() {
            if word != 0 {
                let bit = msb_index(word) as usize;
                return Some((word_idx * 64 + bit) as u32);
            }
        }
        None
    }

    fn find_prev_chunk(&self, chunk_id: u32) -> Option<u32> {
        let idx = chunk_id as usize;
        let word_idx = idx / 64;
        let bit_idx = idx % 64;
        if word_idx >= self.chunk_bitmap.len() {
            return self.find_highest_chunk();
        }
        let mut word = self.chunk_bitmap[word_idx];
        if bit_idx > 0 {
            word &= (1u64 << bit_idx) - 1;
        } else {
            word = 0;
        }
        if word != 0 {
            let bit = msb_index(word) as usize;
            return Some((word_idx * 64 + bit) as u32);
        }
        for idx in (0..word_idx).rev() {
            let word = self.chunk_bitmap[idx];
            if word != 0 {
                let bit = msb_index(word) as usize;
                return Some((idx * 64 + bit) as u32);
            }
        }
        None
    }

    fn find_next_chunk(&self, chunk_id: u32) -> Option<u32> {
        let idx = chunk_id as usize;
        let word_idx = idx / 64;
        let bit_idx = idx % 64;
        if word_idx >= self.chunk_bitmap.len() {
            return None;
        }
        let mut word = self.chunk_bitmap[word_idx];
        if bit_idx < 63 {
            word &= !0u64 << (bit_idx + 1);
        } else {
            word = 0;
        }
        if word != 0 {
            let bit = lsb_index(word) as usize;
            return Some((word_idx * 64 + bit) as u32);
        }
        for idx in (word_idx + 1)..self.chunk_bitmap.len() {
            let word = self.chunk_bitmap[idx];
            if word != 0 {
                let bit = lsb_index(word) as usize;
                return Some((idx * 64 + bit) as u32);
            }
        }
        None
    }
}

#[derive(Debug, Clone)]
pub struct OrderBook {
    bids: BookSide,
    asks: BookSide,
    arena: OrderArena,
    order_index: OrderIndex,
}

impl Default for OrderBook {
    fn default() -> Self {
        Self::with_capacity(DEFAULT_ARENA_CAPACITY)
    }
}

impl OrderBook {
    pub fn with_capacity(capacity: u32) -> Self {
        Self {
            bids: BookSide::new(Side::Buy),
            asks: BookSide::new(Side::Sell),
            arena: OrderArena::with_capacity(capacity),
            order_index: OrderIndex::sparse(capacity as usize),
        }
    }

    pub fn with_capacity_and_order_id_range(
        capacity: u32,
        order_id_base: OrderId,
        order_id_len: usize,
    ) -> Self {
        Self {
            bids: BookSide::new(Side::Buy),
            asks: BookSide::new(Side::Sell),
            arena: OrderArena::with_capacity(capacity),
            order_index: OrderIndex::dense(order_id_base, order_id_len),
        }
    }

    pub fn with_order_id_range(order_id_base: OrderId, order_id_len: usize) -> Self {
        Self::with_capacity_and_order_id_range(
            DEFAULT_ARENA_CAPACITY,
            order_id_base,
            order_id_len,
        )
    }

    pub fn insert(&mut self, mut order: Order) -> bool {
        if self.order_index.get(&order.order_id).is_some() {
            return false;
        }

        order.prev_idx = NULL_INDEX;
        order.next_idx = NULL_INDEX;

        let side = order.side;
        let price = order.price;
        let order_id = order.order_id;

        let handle = self.arena.insert(order);
        if !self.order_index.insert(order_id, handle) {
            let _ = self.arena.remove(handle);
            return false;
        }

        let (arena, side_book) = match side {
            Side::Buy => (&mut self.arena, &mut self.bids),
            Side::Sell => (&mut self.arena, &mut self.asks),
        };
        side_book.insert(price, arena, handle);
        true
    }

    pub fn remove(&mut self, order_id: &OrderId) -> Option<Order> {
        let handle = self.order_index.remove(order_id)?;
        let (side, price) = match self.arena.get(handle) {
            Some(order) => (order.side, order.price),
            None => return None,
        };

        let (arena, side_book) = match side {
            Side::Buy => (&mut self.arena, &mut self.bids),
            Side::Sell => (&mut self.arena, &mut self.asks),
        };
        if let Some(level) = side_book.level_mut(price) {
            level.unlink(arena, handle);
        }
        side_book.remove_level_if_empty(price);

        arena.remove(handle)
    }

    pub fn get(&self, order_id: &OrderId) -> Option<Order> {
        let handle = self.order_index.get(order_id)?;
        self.arena.get_full(handle)
    }

    pub fn get_mut(&mut self, order_id: &OrderId) -> Option<Order> {
        let handle = self.order_index.get(order_id)?;
        self.arena.get_full(handle)
    }

    pub fn best_price(&mut self, side: Side) -> Option<Price> {
        match side {
            Side::Buy => self.bids.best_price(),
            Side::Sell => self.asks.best_price(),
        }
    }

    pub fn available_qty(&self, taker_side: Side, limit_price: Price, needed: Quantity) -> Quantity {
        let book_side = match taker_side {
            Side::Buy => &self.asks,
            Side::Sell => &self.bids,
        };

        let mut total: Quantity = 0;
        let mut price = book_side.find_best_price();
        while let Some(level_price) = price {
            if !price_crosses(taker_side, limit_price, level_price) {
                break;
            }
            if let Some(level) = book_side.level(level_price) {
                total = total.saturating_add(level.total_qty);
                if total >= needed {
                    break;
                }
            }
            price = book_side.find_next_best(level_price);
        }
        total
    }

    pub fn front_order_id(&self, side: Side, price: Price) -> Option<OrderId> {
        let level = match side {
            Side::Buy => self.bids.level(price),
            Side::Sell => self.asks.level(price),
        }?;
        let handle = level.head_idx;
        if handle == NULL_INDEX {
            return None;
        }
        self.arena.get(handle).map(|order| order.order_id)
    }

    pub fn pop_front_order_id(&mut self, side: Side, price: Price) -> Option<OrderId> {
        let (arena, side_book) = match side {
            Side::Buy => (&mut self.arena, &mut self.bids),
            Side::Sell => (&mut self.arena, &mut self.asks),
        };
        let level = side_book.level_mut(price)?;
        let handle = level.pop_front(arena)?;
        let order_id = arena.get(handle).map(|order| order.order_id);
        if level.is_empty() {
            side_book.remove_level(price);
        }
        order_id
    }

    pub fn remove_level_if_empty(&mut self, side: Side, price: Price) {
        self.side_mut(side).remove_level_if_empty(price);
    }

    pub fn orders_for_account(&self, account_id: &AccountId) -> Vec<OrderId> {
        self.arena
            .iter()
            .filter(|order| &order.account_id == account_id)
            .map(|order| order.order_id)
            .collect()
    }

    pub fn iter_orders(&self) -> impl Iterator<Item = Order> + '_ {
        self.arena.iter_full()
    }

    pub fn snapshot(&self, depth: Option<usize>) -> (Vec<BookLevel>, Vec<BookLevel>) {
        let bids = self.bids.snapshot(depth);
        let asks = self.asks.snapshot(depth);
        (bids, asks)
    }

    pub fn snapshot_state(&self) -> OrderBookSnapshot {
        let arena = OrderArenaSnapshot::from_arena(&self.arena);
        let mut order_map = self.order_index.entries();
        order_map.sort_by_key(|entry| entry.order_id);
        let (order_map_base, order_map_len) = self
            .order_index
            .dense_range()
            .and_then(|(base, len)| u32::try_from(len).ok().map(|len| (Some(base), Some(len))))
            .unwrap_or((None, None));

        OrderBookSnapshot {
            arena,
            order_map,
            order_map_base,
            order_map_len,
            bids: BookSideSnapshot::from_side(&self.bids),
            asks: BookSideSnapshot::from_side(&self.asks),
        }
    }

    pub fn restore_from_snapshot(snapshot: OrderBookSnapshot) -> Self {
        let OrderBookSnapshot {
            arena,
            order_map,
            order_map_base,
            order_map_len,
            bids,
            asks,
        } = snapshot;

        let arena = arena.into_arena();
        let mut index = match (order_map_base, order_map_len) {
            (Some(base), Some(len)) => OrderIndex::dense(base, len as usize),
            _ => OrderIndex::sparse(order_map.len()),
        };
        for entry in order_map {
            index.insert(entry.order_id, entry.handle);
        }

        Self {
            bids: bids.into_side(),
            asks: asks.into_side(),
            arena,
            order_index: index,
        }
    }

    pub fn match_order(&mut self, taker: &mut Order) -> Vec<MatchResult> {
        let mut matches = Vec::new();
        let opposing = taker.side.opposite();

        'matching: while taker.remaining_qty > 0 {
            let best_price = match self.best_price(opposing) {
                Some(price) => price,
                None => break,
            };

            if !price_crosses(taker.side, taker.price, best_price) {
                break;
            }

            let (arena, order_index, side_book) = match opposing {
                Side::Buy => (&mut self.arena, &mut self.order_index, &mut self.bids),
                Side::Sell => (&mut self.arena, &mut self.order_index, &mut self.asks),
            };

            let (remove_level, filled) = {
                let level = match side_book.level_mut(best_price) {
                    Some(level) => level,
                    None => {
                        side_book.remove_level_if_empty(best_price);
                        continue 'matching;
                    }
                };

                let maker_handle = level.head_idx;
                if maker_handle == NULL_INDEX {
                    (level.is_empty(), None)
                } else if let Some(maker) = arena.get_mut(maker_handle) {
                    let available = maker.remaining_qty;
                    let fill_qty = taker.remaining_qty.min(available);
                    maker.remaining_qty = maker.remaining_qty.saturating_sub(fill_qty);
                    taker.remaining_qty = taker.remaining_qty.saturating_sub(fill_qty);

                    let maker_account_id = maker.account_id;
                    let maker_filled = maker.remaining_qty == 0;
                    let maker_order_id = maker.order_id;

                    level.total_qty = level.total_qty.saturating_sub(fill_qty);
                    if maker_filled {
                        level.pop_front(arena);
                    }
                    let level_empty = level.is_empty();
                    (
                        level_empty,
                        Some((
                            maker_handle,
                            fill_qty,
                            maker_account_id,
                            maker_filled,
                            maker_order_id,
                        )),
                    )
                } else {
                    level.pop_front(arena);
                    (level.is_empty(), None)
                }
            };

            if remove_level {
                side_book.remove_level(best_price);
            }

            let (
                maker_handle,
                fill_qty,
                maker_account_id,
                maker_filled,
                maker_order_id,
            ) = match filled {
                Some(values) => values,
                None => continue,
            };

            let maker_expire_at = arena
                .meta(maker_handle)
                .and_then(|meta| meta.expire_at);

            matches.push(MatchResult {
                maker_order_id,
                maker_account_id,
                price: best_price,
                quantity: fill_qty,
                maker_filled,
                maker_expire_at,
            });

            if maker_filled {
                order_index.remove(&maker_order_id);
                arena.remove(maker_handle);
            }
        }

        matches
    }

    fn side_mut(&mut self, side: Side) -> &mut BookSide {
        match side {
            Side::Buy => &mut self.bids,
            Side::Sell => &mut self.asks,
        }
    }
}

#[derive(Debug, Clone)]
pub struct MatchResult {
    pub maker_order_id: OrderId,
    pub maker_account_id: AccountId,
    pub price: Price,
    pub quantity: Quantity,
    pub maker_filled: bool,
    pub maker_expire_at: Option<Timestamp>,
}

#[derive(Debug, Clone, Copy)]
pub struct SizeReport {
    pub order: usize,
    pub order_core: usize,
    pub order_meta: usize,
    pub price_level: usize,
}

pub fn size_report() -> SizeReport {
    SizeReport {
        order: std::mem::size_of::<Order>(),
        order_core: std::mem::size_of::<OrderCore>(),
        order_meta: std::mem::size_of::<OrderMeta>(),
        price_level: std::mem::size_of::<PriceLevel>(),
    }
}

#[derive(Debug, Clone, Archive, RkyvSerialize, RkyvDeserialize)]
#[archive(check_bytes)]
pub struct OrderBookSnapshot {
    arena: OrderArenaSnapshot,
    order_map: Vec<OrderMapEntry>,
    order_map_base: Option<OrderId>,
    order_map_len: Option<u32>,
    bids: BookSideSnapshot,
    asks: BookSideSnapshot,
}

#[derive(Debug, Clone, Archive, RkyvSerialize, RkyvDeserialize)]
#[archive(check_bytes)]
struct OrderArenaSnapshot {
    slots: Vec<SlotSnapshot>,
    meta: Vec<Option<OrderMetaSnapshot>>,
    next_free: OrderHandle,
}

impl OrderArenaSnapshot {
    fn from_arena(arena: &OrderArena) -> Self {
        let slots = arena
            .slots
            .iter()
            .map(|slot| match slot {
                Slot::Occupied(order) => SlotSnapshot::Occupied(OrderCoreSnapshot::from_core(order)),
                Slot::Vacant { next_free } => SlotSnapshot::Vacant { next_free: *next_free },
            })
            .collect();
        let meta = arena
            .meta
            .iter()
            .map(|meta| meta.as_ref().map(OrderMetaSnapshot::from_meta))
            .collect();
        Self {
            slots,
            meta,
            next_free: arena.next_free,
        }
    }

    fn into_arena(self) -> OrderArena {
        let slots = self
            .slots
            .into_iter()
            .map(|slot| match slot {
                SlotSnapshot::Occupied(order) => Slot::Occupied(order.into_core()),
                SlotSnapshot::Vacant { next_free } => Slot::Vacant { next_free },
            })
            .collect();
        let meta = self
            .meta
            .into_iter()
            .map(|meta| meta.map(OrderMetaSnapshot::into_meta))
            .collect();
        OrderArena {
            slots,
            meta,
            next_free: self.next_free,
        }
    }
}

#[derive(Debug, Clone, Archive, RkyvSerialize, RkyvDeserialize)]
#[archive(check_bytes)]
enum SlotSnapshot {
    Occupied(OrderCoreSnapshot),
    Vacant { next_free: OrderHandle },
}

#[derive(Debug, Clone, Archive, RkyvSerialize, RkyvDeserialize)]
#[archive(check_bytes)]
struct OrderCoreSnapshot {
    order_id: OrderId,
    account_id: AccountId,
    side: Side,
    price: Price,
    remaining_qty: Quantity,
    prev_idx: OrderHandle,
    next_idx: OrderHandle,
}

impl OrderCoreSnapshot {
    fn from_core(order: &OrderCore) -> Self {
        Self {
            order_id: order.order_id,
            account_id: order.account_id,
            side: order.side,
            price: order.price,
            remaining_qty: order.remaining_qty,
            prev_idx: order.prev_idx,
            next_idx: order.next_idx,
        }
    }

    fn into_core(self) -> OrderCore {
        OrderCore {
            order_id: self.order_id,
            account_id: self.account_id,
            side: self.side,
            price: self.price,
            remaining_qty: self.remaining_qty,
            prev_idx: self.prev_idx,
            next_idx: self.next_idx,
        }
    }
}

#[derive(Debug, Clone, Archive, RkyvSerialize, RkyvDeserialize)]
#[archive(check_bytes)]
struct OrderMetaSnapshot {
    original_qty: Quantity,
    time_in_force: TimeInForce,
    timestamp: Timestamp,
    expire_at: Option<Timestamp>,
    origin_command_id: CommandId,
    origin_command_seq: u64,
    next_event_index: u32,
}

impl OrderMetaSnapshot {
    fn from_meta(meta: &OrderMeta) -> Self {
        Self {
            original_qty: meta.original_qty,
            time_in_force: meta.time_in_force,
            timestamp: meta.timestamp,
            expire_at: meta.expire_at,
            origin_command_id: meta.origin_command_id,
            origin_command_seq: meta.origin_command_seq,
            next_event_index: meta.next_event_index,
        }
    }

    fn into_meta(self) -> OrderMeta {
        OrderMeta {
            original_qty: self.original_qty,
            time_in_force: self.time_in_force,
            timestamp: self.timestamp,
            expire_at: self.expire_at,
            origin_command_id: self.origin_command_id,
            origin_command_seq: self.origin_command_seq,
            next_event_index: self.next_event_index,
        }
    }
}

#[derive(Debug, Clone, Archive, RkyvSerialize, RkyvDeserialize)]
#[archive(check_bytes)]
struct OrderMapEntry {
    order_id: OrderId,
    handle: OrderHandle,
}

#[derive(Debug, Clone, Archive, RkyvSerialize, RkyvDeserialize)]
#[archive(check_bytes)]
struct BookSideSnapshot {
    side: Side,
    chunks: Vec<PriceChunkSnapshot>,
    chunk_bitmap: Vec<u64>,
    best_price: Option<Price>,
}

impl BookSideSnapshot {
    fn from_side(side: &BookSide) -> Self {
        let mut chunks = side
            .chunks
            .iter()
            .map(|(chunk_id, chunk)| PriceChunkSnapshot::from_chunk(*chunk_id, chunk))
            .collect::<Vec<_>>();
        chunks.sort_by_key(|chunk| chunk.chunk_id);
        Self {
            side: side.side,
            chunks,
            chunk_bitmap: side.chunk_bitmap.clone(),
            best_price: side.best_price,
        }
    }

    fn into_side(self) -> BookSide {
        let mut chunks = HashMap::with_hasher(NoHashBuildHasher);
        for chunk in self.chunks {
            chunks.insert(chunk.chunk_id, chunk.into_chunk());
        }
        BookSide {
            side: self.side,
            chunks,
            chunk_bitmap: self.chunk_bitmap,
            best_price: self.best_price,
        }
    }
}

#[derive(Debug, Clone, Archive, RkyvSerialize, RkyvDeserialize)]
#[archive(check_bytes)]
struct PriceChunkSnapshot {
    chunk_id: u32,
    base_price: Price,
    bitmap: [u64; BITMAP_WORDS],
    levels: [Option<PriceLevelSnapshot>; CHUNK_SIZE],
}

impl PriceChunkSnapshot {
    fn from_chunk(chunk_id: u32, chunk: &PriceChunk) -> Self {
        let levels = std::array::from_fn(|idx| {
            chunk.levels[idx]
                .as_ref()
                .map(PriceLevelSnapshot::from_level)
        });
        Self {
            chunk_id,
            base_price: chunk.base_price,
            bitmap: chunk.bitmap,
            levels,
        }
    }

    fn into_chunk(self) -> PriceChunk {
        let levels = std::array::from_fn(|idx| {
            self.levels[idx]
                .as_ref()
                .map(PriceLevelSnapshot::to_level)
        });
        PriceChunk {
            base_price: self.base_price,
            bitmap: self.bitmap,
            levels,
        }
    }
}

#[derive(Debug, Clone, Archive, RkyvSerialize, RkyvDeserialize)]
#[archive(check_bytes)]
struct PriceLevelSnapshot {
    price: Price,
    head_idx: OrderHandle,
    tail_idx: OrderHandle,
    total_qty: Quantity,
    order_count: u32,
}

impl PriceLevelSnapshot {
    fn from_level(level: &PriceLevel) -> Self {
        Self {
            price: level.price,
            head_idx: level.head_idx,
            tail_idx: level.tail_idx,
            total_qty: level.total_qty,
            order_count: level.order_count,
        }
    }

    fn to_level(&self) -> PriceLevel {
        PriceLevel {
            price: self.price,
            head_idx: self.head_idx,
            tail_idx: self.tail_idx,
            total_qty: self.total_qty,
            order_count: self.order_count,
        }
    }
}

fn chunk_index(price: Price) -> (u32, usize) {
    let chunk = (price / CHUNK_SIZE as Price) as u32;
    let tick = (price % CHUNK_SIZE as Price) as usize;
    (chunk, tick)
}

fn lsb_index(bitmap: u64) -> u64 {
    bitmap.trailing_zeros() as u64
}

fn msb_index(bitmap: u64) -> u64 {
    (u64::BITS - 1 - bitmap.leading_zeros()) as u64
}

fn price_crosses(taker_side: Side, taker_price: Price, book_price: Price) -> bool {
    match taker_side {
        Side::Buy => taker_price >= book_price,
        Side::Sell => taker_price <= book_price,
    }
}
