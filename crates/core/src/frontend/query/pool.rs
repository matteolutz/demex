use crate::{
    FrontendQuery,
    pool::{PoolItem, PoolType},
};

#[derive(Debug)]
pub struct PoolItemQuery {
    pub pool_type: PoolType,
    pub id: u32,
}

impl FrontendQuery for PoolItemQuery {
    type Response = Option<PoolItem>;

    fn respond(self, payload: super::FrontendQueryHandlerPayload) -> Self::Response {
        let pool = payload.show.get_pool(self.pool_type);
        pool.get(self.pool_type, self.id).ok()
    }
}
