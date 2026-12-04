use reqwest::Request;
use serde::de::DeserializeOwned;
use std::time::Duration;

use super::query::QueryPairs;
use crate::{
    error::{Error, Result},
    http_client::response::Response,
};

#[derive(Debug, Clone)]
pub struct HttpClient {
    http: reqwest::Client,
    base_url: url::Url,
    api_key: String,
    timeout: Duration,
}

impl HttpClient {
    pub(crate) fn new(
        http: reqwest::Client,
        base_url: url::Url,
        api_key: String,
        timeout: Duration,
    ) -> Self {
        Self {
            http,
            base_url,
            api_key,
            timeout,
        }
    }

    pub(crate) async fn get<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &QueryPairs,
    ) -> Result<T> {
        self.get_response::<T>(path, query).await?.into_data(path)
    }

    pub(crate) async fn get_response<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &QueryPairs,
    ) -> Result<Response<T>> {
        let url = self.build_url(path, query);

        let fut = self.send_and_decode(path, &url);

        fut.await
    }

    async fn send_and_decode<T: DeserializeOwned>(
        &self,
        path: &str,
        url: &url::Url,
    ) -> Result<Response<T>> {
        let response = self
            .http
            .get(url.as_str())
            .header("X-api-key", &self.api_key)
            .timeout(self.timeout)
            .send()
            .await
            .map_err(|e| self.map_transport_err(e, path))?;

        let status = response.status();
        if !status.is_success() {
            return Err(Error::Http {
                path: path.to_owned(),
                status: Some(status.as_u16()),
                detail: None,
            });
        }
        let body = response
            .text()
            .await
            .map_err(|e| self.map_transport_err(e, path))?;

        // if let Some(sink) = &self.capture {
        //     let _ = sink.record(path, url.query(), status.as_u16(), &body);
        // }

        Response::<T>::parse(&body, path, status.as_u16())
    }

    fn build_url(&self, path: &str, query: &QueryPairs) -> url::Url {
        debug_assert!(path.starts_with('/'), "path must start with /: {path}");
        let mut url = self.base_url.clone();
        let prefix = self.base_url.path().trim_end_matches('/');

        url.set_path(&format!("{prefix}{path}"));
        url.set_query(query.encode().as_deref());
        url
    }

    fn map_transport_err(&self, source: reqwest::Error, path: &str) -> Error {
        let status = source.status().map(|s| s.as_u16());
        if source.is_timeout() {
            Error::Timeout {
                path: path.to_owned(),
                timeout: self.timeout,
            }
        } else if source.is_connect() {
            Error::Connect {
                path: path.to_owned(),
                source,
            }
        } else {
            Error::Http {
                path: path.to_owned(),
                status,
                detail: Some(source.to_string()),
            }
        }
    }
}
