use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

use reqwest::header::{ACCEPT, ACCEPT_LANGUAGE, CONTENT_TYPE, HeaderMap, HeaderValue};
use reqwest::redirect::Policy;

use crate::error::{AppError, AppResult};

pub const USER_AGENT: &str = "LenzFeede/0.1 (personal feed reader)";
pub const BROWSER_USER_AGENT: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0 Safari/537.36";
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

    /// Fetch an article page as a browser navigation. Some publishers block
    /// non-browser clients even though the page is publicly readable.
    fn get_page<'a>(&'a self, url: &'a str) -> BoxFuture<'a, AppResult<HttpResponse>>;

    fn post_form<'a>(
        &'a self,
        url: &'a str,
        body: &'a str,
    ) -> BoxFuture<'a, AppResult<HttpResponse>>;
}

#[derive(Clone)]
pub struct ReqwestClient {
    client: reqwest::Client,
    page_client: reqwest::Client,
}

impl ReqwestClient {
    pub fn new() -> AppResult<Self> {
        let client = reqwest::Client::builder()
            .user_agent(USER_AGENT)
            .timeout(TIMEOUT)
            .redirect(Policy::limited(10))
            .build()
            .map_err(|error| AppError::Unreachable(error.to_string()))?;

        let mut headers = HeaderMap::new();
        headers.insert(
            ACCEPT,
            HeaderValue::from_static(
                "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8",
            ),
        );
        headers.insert(ACCEPT_LANGUAGE, HeaderValue::from_static("en-US,en;q=0.9"));
        headers.insert("sec-fetch-dest", HeaderValue::from_static("document"));
        headers.insert("sec-fetch-mode", HeaderValue::from_static("navigate"));
        headers.insert("sec-fetch-site", HeaderValue::from_static("none"));
        headers.insert("upgrade-insecure-requests", HeaderValue::from_static("1"));

        let page_client = reqwest::Client::builder()
            .user_agent(BROWSER_USER_AGENT)
            .default_headers(headers)
            .timeout(TIMEOUT)
            .redirect(Policy::limited(10))
            .build()
            .map_err(|error| AppError::Unreachable(error.to_string()))?;

        Ok(Self {
            client,
            page_client,
        })
    }
}

async fn response(response: reqwest::Response) -> AppResult<HttpResponse> {
    let status = response.status().as_u16();
    let final_url = response.url().to_string();
    let body = response.text().await?;

    Ok(HttpResponse {
        status,
        body,
        final_url,
    })
}

impl HttpClient for ReqwestClient {
    fn get<'a>(&'a self, url: &'a str) -> BoxFuture<'a, AppResult<HttpResponse>> {
        let client = self.client.clone();
        let url = url.to_string();

        Box::pin(async move { response(client.get(&url).send().await?).await })
    }

    fn get_page<'a>(&'a self, url: &'a str) -> BoxFuture<'a, AppResult<HttpResponse>> {
        let client = self.page_client.clone();
        let url = url.to_string();

        Box::pin(async move { response(client.get(&url).send().await?).await })
    }

    fn post_form<'a>(
        &'a self,
        url: &'a str,
        body: &'a str,
    ) -> BoxFuture<'a, AppResult<HttpResponse>> {
        let client = self.page_client.clone();
        let url = url.to_string();
        let body = body.to_string();

        Box::pin(async move {
            let request = client
                .post(&url)
                .header(
                    CONTENT_TYPE,
                    "application/x-www-form-urlencoded;charset=UTF-8",
                )
                .body(body);
            response(request.send().await?).await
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
        posts: HashMap<String, HttpResponse>,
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

        pub fn post_route(mut self, url: &str, status: u16, body: &str) -> Self {
            self.posts.insert(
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
                    Err(AppError::Unreachable(
                        "simulated network failure".to_string(),
                    ))
                } else {
                    Ok(response)
                }
            })
        }

        fn get_page<'a>(&'a self, url: &'a str) -> BoxFuture<'a, AppResult<HttpResponse>> {
            self.get(url)
        }

        fn post_form<'a>(
            &'a self,
            url: &'a str,
            _body: &'a str,
        ) -> BoxFuture<'a, AppResult<HttpResponse>> {
            let response = self
                .posts
                .get(url)
                .cloned()
                .unwrap_or_else(|| HttpResponse {
                    status: 404,
                    body: String::new(),
                    final_url: url.to_string(),
                });
            Box::pin(async move { Ok(response) })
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

    #[tokio::test]
    async fn page_requests_use_browser_navigation_headers() {
        use wiremock::matchers::method;
        use wiremock::{Mock, MockServer, ResponseTemplate};

        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(200).set_body_string("<html/>"))
            .mount(&server)
            .await;

        let client = ReqwestClient::new().unwrap();
        let response = client.get_page(&server.uri()).await.unwrap();
        let requests = server.received_requests().await.unwrap();
        let headers = &requests[0].headers;

        assert_eq!(response.status, 200);
        assert_eq!(response.body, "<html/>");
        assert_eq!(headers["user-agent"], BROWSER_USER_AGENT);
        assert_eq!(headers["sec-fetch-mode"], "navigate");
        assert_eq!(headers["sec-fetch-dest"], "document");
        assert_eq!(headers["accept-language"], "en-US,en;q=0.9");
    }
}
