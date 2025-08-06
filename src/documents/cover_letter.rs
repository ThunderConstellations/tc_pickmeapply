use handlebars::Handlebars;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Serialize, Deserialize)]
pub struct CoverLetter {
    pub content: String,
    pub template: String,
    pub recipient_name: String,
    pub recipient_title: String,
    pub company: String,
    pub job_title: String,
    pub user_name: String,
    pub user_contact: String,
}

pub struct CoverLetterGenerator {
    templates: HashMap<String, Handlebars<'static>>,
}

impl CoverLetterGenerator {
    pub fn new() -> Self {
        let mut templates = HashMap::new();
        
        // Register professional template
        let mut professional_template = Handlebars::new();
        professional_template.register_template_string("professional", include_str!("../../../assets/templates/professional_cover_letter.hbs")).unwrap();
        professional_template.register_helper("format_date", Box::new(format_date_helper));
        templates.insert("professional".to_string(), professional_template);
        
        // Register casual template
        let mut casual_template = Handlebars::new();
        casual_template.register_template_string("casual", include_str!("../../../assets/templates/casual_cover_letter.hbs")).unwrap();
        casual_template.register_helper("format_date", Box::new(format_date_helper));
        templates.insert("casual".to_string(), casual_template);
        
        // Register creative template
        let mut creative_template = Handlebars::new();
        creative_template.register_template_string("creative", include_str!("../../../assets/templates/creative_cover_letter.hbs")).unwrap();
        creative_template.register_helper("format_date", Box::new(format_date_helper));
        templates.insert("creative".to_string(), creative_template);
        
        Self { templates }
    }
    
    pub fn generate_cover_letter(&self, cover_letter: &CoverLetter) -> Result<String, String> {
        if let Some(template) = self.templates.get(&cover_letter.template) {
            let data = serde_json::json!({
                "content": cover_letter.content,
                "recipient_name": cover_letter.recipient_name,
                "recipient_title": cover_letter.recipient_title,
                "company": cover_letter.company,
                "job_title": cover_letter.job_title,
                "user_name": cover_letter.user_name,
                "user_contact": cover_letter.user_contact,
                "date": chrono::Utc::now().format("%B %d, %Y").to_string(),
            });
            
            template.render("professional", &data)
                .map_err(|e| format!("Failed to render cover letter: {}", e))
        } else {
            Err("Template not found".to_string())
        }
    }
}

fn format_date_helper(
    h: &handlebars::Helper<'_, '_>,
    _: &handlebars::Handlebars<'_>,
    _: &handlebars::Context,
    _: &mut handlebars::RenderContext<'_, '_>,
    out: &mut dyn handlebars::Output,
) -> handlebars::HelperResult {
    let param = h.param(0).unwrap().value().as_str().unwrap_or("");
    // Format date logic here
    out.write(param)?;
    Ok(())
}

#[derive(Debug)]
pub struct CoverLetterTemplate {
    pub name: String,
    pub content: String,
}

impl CoverLetterTemplate {
    pub fn professional() -> Self {
        Self {
            name: "Professional".to_string(),
            content: include_str!("../../assets/templates/professional_cover_letter.hbs").to_string(),
        }
    }
    
    pub fn casual() -> Self {
        Self {
            name: "Casual".to_string(),
            content: include_str!("../../assets/templates/casual_cover_letter.hbs").to_string(),
        }
    }
    
    pub fn creative() -> Self {
        Self {
            name: "Creative".to_string(),
            content: include_str!("../../assets/templates/creative_cover_letter.hbs").to_string(),
        }
    }
}
