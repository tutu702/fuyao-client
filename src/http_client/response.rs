use crate::{
    error::{Error, ErrorCode},
    http_client::snippet_of,
};

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Response<T> {
    pub code: ErrorCode,
    #[serde(default)]
    pub message: Option<String>,
    #[serde(default)]
    pub request_id: Option<String>,
    #[serde(default)]
    pub data: Option<T>,
}

#[derive(serde::Deserialize)]
struct Raw {
    code: Option<serde_json::Value>,
    #[serde(default)]
    message: Option<String>,
    #[serde(default)]
    request_id: Option<String>,
    #[serde(default)]
    data: Option<serde_json::Value>,
}

impl<T> Response<T> {
    pub(crate) fn parse(body: &str, path: &str, status: u16) -> Result<Self, Error>
    where
        T: serde::de::DeserializeOwned,
    {
        let value: serde_json::Value =
            serde_json::from_str(body).map_err(|source| Error::Decode {
                path: path.to_owned(),
                status,
                source,
                snippet: snippet_of(body),
            })?;

        Self::from_value(value, path, status, body)
    }

    pub(crate) fn from_value(
        value: serde_json::Value,
        path: &str,
        status: u16,
        body: &str,
    ) -> Result<Self, Error>
    where
        T: serde::de::DeserializeOwned,
    {
        let raw: Raw = serde_json::from_value(value).map_err(|source| Error::Decode {
            path: path.to_owned(),
            status,
            source,
            snippet: snippet_of(body),
        })?;

        let Some(serde_json::Value::Number(code_num)) = raw.code else {
            return Err(Error::MalformedResponse {
                path: path.to_owned(),
            });
        };

        let code = ErrorCode(
            code_num
                .as_i64()
                .and_then(|v| i32::try_from(v).ok())
                .unwrap_or(i32::MIN),
        );
        let data: Option<T> = match raw.data {
            None | Some(serde_json::Value::Null) => None,
            Some(v) => Some(serde_json::from_value(v).map_err(|source| Error::Decode {
                path: path.to_owned(),
                status,
                source,
                snippet: snippet_of(body),
            })?),
        };

        if code != ErrorCode::OK {
            return Err(Error::Api {
                code,
                message: raw.message.clone(),
                request_id: raw.request_id.clone(),
                path: path.to_owned(),
            });
        }

        Ok(Self {
            code,
            message: raw.message,
            request_id: raw.request_id,
            data,
        })
    }

    pub(crate) fn into_data(self, path: &str) -> Result<T, Error> {
        self.data.ok_or_else(|| Error::EmptyData {
            path: path.to_owned(),
        })
    }
}
