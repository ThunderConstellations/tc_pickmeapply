use scraper::{Html, Selector};
use reqwest::Client;

pub struct WebScraper {
    client: Client,
}

impl WebScraper {
    pub fn new() -> Self {
        Self {
            client: Client::new(),
        }
    }
    
    pub async fn scrape_url(&self, url: &str) -> Result<String, String> {
        let response = self.client.get(url)
            .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
            .send()
            .await
            .map_err(|e| format!("Failed to fetch URL: {}", e))?;
        
        if !response.status().is_success() {
            return Err(format!("Failed to fetch URL: HTTP {}", response.status()));
        }
        
        response.text().await
            .map_err(|e| format!("Failed to read response: {}", e))
    }
    
    pub fn extract_text_by_selector(&self, html: &str, selector_str: &str) -> Result<Vec<String>, String> {
        let document = Html::parse_document(html);
        let selector = Selector::parse(selector_str)
            .map_err(|e| format!("Failed to parse selector: {}", e))?;
        
        let texts: Vec<String> = document.select(&selector)
            .map(|element| element.text().collect::<String>())
            .collect();
        
        Ok(texts)
    }
    
    pub fn extract_links_by_selector(&self, html: &str, selector_str: &str) -> Result<Vec<String>, String> {
        let document = Html::parse_document(html);
        let selector = Selector::parse(selector_str)
            .map_err(|e| format!("Failed to parse selector: {}", e))?;
        
        let links: Vec<String> = document.select(&selector)
            .filter_map(|element| element.value().attr("href"))
            .map(|href| href.to_string())
            .collect();
        
        Ok(links)
    }
    
    pub fn extract_forms(&self, html: &str) -> Result<Vec<Form>, String> {
        let document = Html::parse_document(html);
        let form_selector = Selector::parse("form")
            .map_err(|e| format!("Failed to parse form selector: {}", e))?;
        
        let mut forms = Vec::new();
        
        for form_element in document.select(&form_selector) {
            let action = form_element.value().attr("action")
                .unwrap_or("")
                .to_string();
            
            let method = form_element.value().attr("method")
                .unwrap_or("get")
                .to_string();
            
            let input_selector = Selector::parse("input")
                .map_err(|e| format!("Failed to parse input selector: {}", e))?;
            
            let mut inputs = Vec::new();
            
            for input_element in form_element.select(&input_selector) {
                let name = input_element.value().attr("name")
                    .unwrap_or("")
                    .to_string();
                
                let input_type = input_element.value().attr("type")
                    .unwrap_or("text")
                    .to_string();
                
                let value = input_element.value().attr("value")
                    .unwrap_or("")
                    .to_string();
                
                inputs.push(FormInput {
                    name,
                    input_type,
                    value,
                });
            }
            
            forms.push(Form {
                action,
                method,
                inputs,
            });
        }
        
        Ok(forms)
    }
}

#[derive(Debug)]
pub struct Form {
    pub action: String,
    pub method: String,
    pub inputs: Vec<FormInput>,
}

#[derive(Debug)]
pub struct FormInput {
    pub name: String,
    pub input_type: String,
    pub value: String,
}
