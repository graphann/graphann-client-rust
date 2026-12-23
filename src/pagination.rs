//! Cursor pagination wrapper.
//!
//! The GraphANN server returns `next_cursor` on the few endpoints that
//! support cursor pagination. Page-aware methods on the SDK return a
//! [`PageStream`] which implements `futures::Stream`, so callers can use
//! `try_next` / `for_each` without manually threading the cursor.

use std::collections::HashSet;
use std::pin::Pin;
use std::task::{Context, Poll};

use futures::Stream;
use serde::de::DeserializeOwned;

use crate::error::Error;
use crate::types::ListShardStatus;

/// One page of results from a cursor-paginated endpoint.
#[derive(Debug, Clone)]
pub struct Page<T> {
    /// Items in this page. Can be empty before the last page.
    pub items: Vec<T>,
    /// Opaque cursor for the next page (absent when exhausted).
    pub next_cursor: Option<String>,
    /// Shards that answered this page. Set only for an index with more than
    /// one shard.
    pub shards: Option<ListShardStatus>,
}

/// Closure invoked to fetch one page given an optional cursor.
type Fetcher<T> = Box<
    dyn FnMut(Option<String>) -> futures::future::BoxFuture<'static, Result<Page<T>, Error>> + Send,
>;

/// Async stream of pages.
///
/// Drop the stream to stop polling early. The stream ends after an error;
/// [`PageStream::resume`] continues it.
pub struct PageStream<T> {
    state: StreamState<T>,
    repeats: Option<RepeatFilter<T>>,
}

enum StreamState<T> {
    Idle {
        fetcher: Fetcher<T>,
        cursor: Option<String>,
    },
    Pending {
        page: futures::future::BoxFuture<'static, Result<Page<T>, Error>>,
        fetcher: Fetcher<T>,
        cursor: Option<String>,
    },
    Failed {
        fetcher: Fetcher<T>,
        cursor: Option<String>,
    },
    Done,
}

/// Drops the items that a listing returns a second time. Only an id of a
/// partial page or a later page can come again, so `seen` stays `None` before
/// the first partial page.
struct RepeatFilter<T> {
    id_of: fn(&T) -> Option<&str>,
    seen: Option<HashSet<String>>,
}

impl<T> RepeatFilter<T> {
    fn apply(&mut self, page: &mut Page<T>) {
        if self.seen.is_none() && page.shards.as_ref().is_some_and(|s| s.partial) {
            self.seen = Some(HashSet::new());
        }
        let Some(seen) = &mut self.seen else { return };
        page.items.retain(|item| match (self.id_of)(item) {
            Some(id) => seen.insert(id.to_owned()),
            None => true,
        });
    }
}

impl<T> PageStream<T>
where
    T: DeserializeOwned + Send + 'static,
{
    pub(crate) fn new<F, Fut>(mut fetcher: F) -> Self
    where
        F: FnMut(Option<String>) -> Fut + Send + 'static,
        Fut: std::future::Future<Output = Result<Page<T>, Error>> + Send + 'static,
    {
        Self {
            state: StreamState::Idle {
                fetcher: Box::new(move |cursor| Box::pin(fetcher(cursor))),
                cursor: None,
            },
            repeats: None,
        }
    }

    pub(crate) fn without_repeats(mut self, id_of: fn(&T) -> Option<&str>) -> Self {
        self.repeats = Some(RepeatFilter { id_of, seen: None });
        self
    }

    /// Continues the stream after an error: the next poll repeats the failed
    /// request with the same cursor.
    ///
    /// Use it after a 429 or 503 that outlasts the retries of the client: wait
    /// for [`Error::retry_after`], then call `resume`. It does nothing when the
    /// stream did not fail.
    pub fn resume(&mut self) {
        self.state = match std::mem::replace(&mut self.state, StreamState::Done) {
            StreamState::Failed { fetcher, cursor } => StreamState::Idle { fetcher, cursor },
            state => state,
        };
    }
}

impl<T> Stream for PageStream<T>
where
    T: DeserializeOwned + Send + 'static + Unpin,
{
    type Item = Result<Page<T>, Error>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        loop {
            match std::mem::replace(&mut this.state, StreamState::Done) {
                StreamState::Idle {
                    mut fetcher,
                    cursor,
                } => {
                    this.state = StreamState::Pending {
                        page: fetcher(cursor.clone()),
                        fetcher,
                        cursor,
                    };
                }
                StreamState::Pending {
                    page: mut fut,
                    fetcher,
                    cursor,
                } => match fut.as_mut().poll(cx) {
                    Poll::Pending => {
                        this.state = StreamState::Pending {
                            page: fut,
                            fetcher,
                            cursor,
                        };
                        return Poll::Pending;
                    }
                    Poll::Ready(Ok(mut page)) => {
                        if page.next_cursor.is_some() {
                            this.state = StreamState::Idle {
                                fetcher,
                                cursor: page.next_cursor.clone(),
                            };
                        }
                        if let Some(repeats) = &mut this.repeats {
                            repeats.apply(&mut page);
                        }
                        return Poll::Ready(Some(Ok(page)));
                    }
                    Poll::Ready(Err(err)) => {
                        this.state = StreamState::Failed { fetcher, cursor };
                        return Poll::Ready(Some(Err(err)));
                    }
                },
                state @ (StreamState::Failed { .. } | StreamState::Done) => {
                    this.state = state;
                    return Poll::Ready(None);
                }
            }
        }
    }
}
