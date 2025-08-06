use handlebars::Handlebars;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Serialize, Deserialize)]
pub struct Resume {
    pub content: String,
    pub template: String,
    pub skills: Vec<String>,
    pub experience: Vec<crate::config::WorkExperience>,
    pub education: Vec<crate::config::Education>,
}

pub struct ResumeGenerator {
    templates: HashMap<String, Handlebars<'static>>,
}

impl ResumeGenerator {
    pub fn new() -> Self {
        let mut templates = HashMap::new();
        
        // Register modern template
        let mut modern_template = Handlebars::new();
        modern_template.register_template_string("modern", include_str!("../../../assets/templates/modern_resume.hbs")).unwrap();
        modern_template.register_helper("format_date", Box::new(format_date_helper));
        modern_template.register_helper("bullet_points", Box::new(bullet_points_helper));
        templates.insert("modern".to_string(), modern_template);
        
        // Register classic template
        let mut classic_template = Handlebars::new();
        classic_template.register_template_string("classic", include_str!("../../../assets/templates/classic_resume.hbs")).unwrap();
        classic_template.register_helper("format_date", Box::new(format_date_helper));
        classic_template.register_helper("bullet_points", Box::new(bullet_points_helper));
        templates.insert("classic".to_string(), classic_template);
        
        // Register creative template
        let mut creative_template = Handlebars::new();
        creative_template.register_template_string("creative", include_str!("../../../assets/templates/creative_resume.hbs")).unwrap();
        creative_template.register_helper("format_date", Box::new(format_date_helper));
        creative_template.register_helper("bullet_points", Box::new(bullet_points_helper));
        templates.insert("creative".to_string(), creative_template);
        
        // Register technical template
        let mut technical_template = Handlebars::new();
        technical_template.register_template_string("technical", include_str!("../../../assets/templates/technical_resume.hbs")).unwrap();
        technical_template.register_helper("format_date", Box::new(format_date_helper));
        technical_template.register_helper("bullet_points", Box::new(bullet_points_helper));
        templates.insert("technical".to_string(), technical_template);
        
        Self { templates }
    }
    
    pub fn generate_resume(&self, resume: &Resume) -> Result<String, String> {
        if let Some(template) = self.templates.get(&resume.template) {
            let data = serde_json::json!({
                "content": resume.content,
                "skills": resume.skills,
                "experience": resume.experience,
                "education": resume.education,
            });
            
            template.render("modern", &data)
                .map_err(|e| format!("Failed to render resume: {}", e))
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

fn bullet_points_helper(
    h: &handlebars::Helper<'_, '_>,
    _: &handlebars::Handlebars<'_>,
    _: &handlebars::Context,
    _: &mut handlebars::RenderContext<'_, '_>,
    out: &mut dyn handlebars::Output,
) -> handlebars::HelperResult {
    let items = h.param(0).unwrap().value().as_array().unwrap();
    for item in items {
        out.write("• ")?;
        out.write(item.as_str().unwrap_or(""))?;
        out.write("\n")?;
    }
    Ok(())
}

#[derive(Debug)]
pub struct ResumeTemplate {
    pub name: String,
    pub content: String,
}

impl ResumeTemplate {
    pub fn modern() -> Self {
        Self {
            name: "Modern".to_string(),
            content: include_str!("../../assets/templates/modern_resume.hbs").to_string(),
        }
    }
    
    pub fn classic() -> Self {
        Self {
            name: "Classic".to_string(),
            content: include_str!("../../assets/templates/classic_resume.hbs").to_string(),
        }
    }
    
    pub fn creative() -> Self {
        Self {
            name: "Creative".to_string(),
            content: include_str!("../../assets/templates/creative_resume.hbs").to_string(),
        }
    }
    
    pub fn technical() -> Self {
        Self {
            name: "Technical".to_string(),
            content: include_str!("../../assets/templates/technical_resume.hbs").to_string(),
        }
    }
}
