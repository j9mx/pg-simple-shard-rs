use pgwire::api::copy::NoopCopyHandler;
use pgwire::api::query::{PlaceholderExtendedQueryHandler, SimpleQueryHandler};
use pgwire::api::results::{QueryResponse, Response};
use pgwire::api::{auth::noop::NoopStartupHandler, ClientInfo, PgWireHandlerFactory};
use pgwire::error::{ErrorInfo, PgWireError, PgWireResult};
use pgwire::messages::PgWireBackendMessage;
use futures::sink::Sink;
use futures::stream;
use std::fmt::Debug;
use std::sync::Arc;

use crate::router::route_query;
use crate::backend::execute_query;

pub struct ProxyQueryHandler;

#[async_trait::async_trait]
impl SimpleQueryHandler for ProxyQueryHandler {
    async fn do_query<'a, 'b: 'a, C>(
        &'b self,
        _client: &mut C,
        query: &'a str,
    ) -> PgWireResult<Vec<Response<'a>>>
    where
        C: ClientInfo + Sink<PgWireBackendMessage> + Unpin + Send + Sync,
        C::Error: Debug,
        PgWireError: From<<C as Sink<PgWireBackendMessage>>::Error>,
    {
        // Log the incoming query
        println!("Received query: {}", query);

        // Route the query to determine target shard
        let target_node = match route_query(query) {
            Ok(node) => node,
            Err(e) => {
                return Ok(vec![Response::Error(Box::new(
                    ErrorInfo::new(
                        "ERROR".to_string(),
                        "P0001".to_string(),
                        e.to_string(),
                    ),
                ))]);
            }
        };

        // Execute the query on the backend
        let (field_infos, data_rows) = match execute_query(target_node, query).await {
            Ok(result) => result,
            Err(e) => {
                return Ok(vec![Response::Error(Box::new(
                    ErrorInfo::new(
                        "ERROR".to_string(),
                        "P0002".to_string(),
                        e.to_string(),
                    ),
                ))]);
            }
        };

        // Convert Vec<DataRow> to a stream
        let row_stream = stream::iter(data_rows.into_iter().map(Ok));

        // Build the query response
        let response = QueryResponse::new(field_infos, row_stream);
        Ok(vec![Response::Query(response)])
    }
}

pub struct ProxyHandlerFactory {
    handler: Arc<ProxyQueryHandler>,
}

impl ProxyHandlerFactory {
    pub fn new() -> Self {
        Self {
            handler: Arc::new(ProxyQueryHandler),
        }
    }
}

impl PgWireHandlerFactory for ProxyHandlerFactory {
    type StartupHandler = NoopStartupHandler;
    type SimpleQueryHandler = ProxyQueryHandler;
    type ExtendedQueryHandler = PlaceholderExtendedQueryHandler;
    type CopyHandler = NoopCopyHandler;

    fn startup_handler(&self) -> Arc<Self::StartupHandler> {
        Arc::new(NoopStartupHandler)
    }

    fn simple_query_handler(&self) -> Arc<Self::SimpleQueryHandler> {
        self.handler.clone()
    }

    fn extended_query_handler(&self) -> Arc<Self::ExtendedQueryHandler> {
        Arc::new(PlaceholderExtendedQueryHandler)
    }

    fn copy_handler(&self) -> Arc<Self::CopyHandler> {
        Arc::new(NoopCopyHandler)
    }
}
