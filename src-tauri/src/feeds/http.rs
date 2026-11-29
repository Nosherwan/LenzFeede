use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

use reqwest::redirect::Policy;

use crate::error::{AppError, AppResult};

pub const USER_AGENT: &str = "news-aggregator/0.1 (personal feed reader)";
pub const TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Debug, Clone)]
pub struct HttpResponse {
    pub status: u16,
    pub body: String,
    pub final_url: String,
}

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// The single seam between the app and the network. Tests substitute a fake.
pub trait HttpClient: Send + Sync {
    fn get<'a>(&'a self, url: &'a str) -> BoxFuture<'a, AppResult<HttpResponse>>;
}

#[derive(Clone)]
pub struct ReqwestClient {
    client: reqwest::Client,
}

impl ReqwestClient {
    pub fn new() -> AppResult<Self> {
        let client = reqwest::Client::builder()
            .user_agent(USER_AGENT)
            .timeout(TIMEOUT)
            .redirect(Policy::limited(10))
            .build()
            .map_err(|error| AppError::Unreachable(error.to_string()))?;
        Ok(Self { client })
    }
}

impl HttpClient for ReqwestClient {
    fn get<'a>(&'a self, url: &'a str) -> BoxFuture<'a, AppResult<HttpResponse>> {
        let client = self.client.clone();
        let url = url.to_string();

        Box::pin(async move {
            let response = client.get(&url).send().await?;
            let status = response.status().as_u16();
            let final_url = response.url().to_string();
            let body = response.text().await?;

            Ok(HttpResponse {
                status,
                body,
                final_url,
            })
        })
    }
}

impl From<reqwest::Error> for AppError {
    fn from(error: reqwest::Error) -> Self {
        if error.is_timeout() {
            AppError::Timeout
        } else {
            AppError::Unreachable(error.to_string())
        }
    }
}

#[cfg(test)]
pub mod testing {
    use std::collections::{HashMap, HashSet};

    use super::*;

    #[derive(Default)]
    pub struct FakeClient {
        routes: HashMap<String, HttpResponse>,
        failures: HashSet<String>,
    }

    impl FakeClient {
        pub fn new() -> Self {
            Self::default()
        }

        pub fn route(mut self, url: &str, status: u16, body: &str) -> Self {
            self.routes.insert(
                url.to_string(),
                HttpResponse {
                    status,
                    body: body.to_string(),
                    final_url: url.to_string(),
                },
            );
            self
        }

        pub fn error(mut self, url: &str) -> Self {
            self.failures.insert(url.to_string());
            self
        }

        pub fn feed(self, url: &str, body: &str) -> Self {
            self.route(url, 200, body)
        }

        pub fn html(self, url: &str, body: &str) -> Self {
            self.route(url, 200, body)
        }
    }

    impl HttpClient for FakeClient {
        fn get<'a>(&'a self, url: &'a str) -> BoxFuture<'a, AppResult<HttpResponse>> {
            let failure = self.failures.contains(url);
            let response = self
                .routes
                .get(url)
                .cloned()
                .unwrap_or_else(|| HttpResponse {
                    status: 404,
                    body: String::new(),
                    final_url: url.to_string(),
                });
            Box::pin(async move {
                if failure {
                    Err(AppError::Unreachable("simulated network failure".to_string()))
                } else {
                    Ok(response)
                }
            })
        }
    }

    #[tokio::test]
    async fn reqwest_client_sends_user_agent_and_maps_response() {
        use wiremock::matchers::{header, method};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(header("user-agent", USER_AGENT))
            .respond_with(ResponseTemplate::new(200).set_body_string("<rss/>"))
            .mount(&server)
            .await;

        let client = ReqwestClient::new().unwrap();
        let response = client.get(&server.uri()).await.unwrap();

        assert_eq!(response.status, 200);
        assert_eq!(response.body, "<rss/>");
        assert_eq!(response.final_url.trim_end_matches('/'), server.uri());
    }
}
