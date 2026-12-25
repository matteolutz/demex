use crate::{FrontendQuery, PoolItemDescriptor, pool::PoolItem};

#[derive(Debug)]
pub struct PoolItemQuery(pub PoolItemDescriptor);

impl FrontendQuery for PoolItemQuery {
    type Response = Option<PoolItem>;

    fn respond(self, payload: super::FrontendQueryHandlerPayload) -> Self::Response {
        let pool = payload.show.get_pool(self.0.pool_type);
        pool.get(self.0).ok()
    }
}
