use crate::ai::AIManager;
use crate::documents::Resume;
use crate::job_boards::JobListing;
use crate::config::UserInfo;

pub struct ApplicationFeatures {
    ai_manager: AIManager,
}

impl ApplicationFeatures {
    pub fn new(ai_manager: AIManager) -> Self {
        Self { ai_manager }
    }
    
    pub async fn generate_tailored_resume(&self, base_resume: &Resume, job: &JobListing) -> Result<Resume, String> {
        let prompt = format!(
            "Customize this resume for the following job description. \
            Keep the same structure but tailor the experience and skills to match the job requirements:\n\n\
            BASE RESUME:\n{}\n\n\
            JOB DESCRIPTION:\n{}",
            base_resume.content, job.description
        );
        
        let tailored_content = self.ai_manager.generate_text(&prompt).await?;
        
        Ok(Resume {
            content: tailored_content,
            template: base_resume.template.clone(),
            skills: base_resume.skills.clone(),
            experience: base_resume.experience.clone(),
            education: base_resume.education.clone(),
        })
    }
    
    pub async fn generate_cover_letter(&self, user_info: &UserInfo, job: &JobListing, company_research: &crate::features::CompanyResearch) -> Result<String, String> {
        let prompt = format!(
            "Write a professional cover letter for this job based on the user's profile and company research:\n\n\
            USER PROFILE:\nName: {}\nEmail: {}\nPhone: {}\n\n\
            JOB DESCRIPTION:\nTitle: {}\nCompany: {}\nDescription: {}\n\n\
            COMPANY RESEARCH:\nCulture: {}\nValues: {}\nRecent News: {}\n\n\
            The cover letter should be professional, concise, and highlight how the user's skills match the job requirements.",
            user_info.name, user_info.email, user_info.phone,
            job.title, job.company, job.description,
            company_research.culture, company_research.values.join(", "), company_research.recent_news.join(", ")
        );
        
        self.ai_manager.generate_text(&prompt).await
    }
    
    pub async fn analyze_job_description(&self, description: &str) -> Result<crate::features::JobAnalysis, String> {
        let prompt = format!(
            "Analyze this job description and extract:\n1. Required skills (comma-separated)\n2. Preferred skills (comma-separated)\n3. Experience level\n4. Salary range (if mentioned)\n5. Key keywords (comma-separated)\n\nJob Description:\n{}",
            description
        );
        
        let response = self.ai_manager.generate_text(&prompt).await?;
        
        // Parse the response to extract structured data
        // In a real implementation, this would be more robust
        let lines: Vec<&str> = response.split('\n').collect();
        
        let required_skills = lines.get(0)
            .and_then(|s| s.split(':').nth(1))
            .map(|s| s.split(',').map(|s| s.trim().to_string()).collect())
            .unwrap_or_default();
            
        let preferred_skills = lines.get(1)
            .and_then(|s| s.split(':').nth(1))
            .map(|s| s.split(',').map(|s| s.trim().to_string()).collect())
            .unwrap_or_default();
            
        let experience_level = lines.get(2)
            .and_then(|s| s.split(':').nth(1))
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
            
        let salary_range = lines.get(3)
            .and_then(|s| s.split(':').nth(1))
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
            
        let keywords = lines.get(4)
            .and_then(|s| s.split(':').nth(1))
            .map(|s| s.split(',').map(|s| s.trim().to_string()).collect())
            .unwrap_or_default();
        
        Ok(crate::features::JobAnalysis {
            required_skills,
            preferred_skills,
            experience_level,
            salary_range: if salary_range.is_empty() { None } else { Some(salary_range) },
            keywords,
        })
    }
    
    pub async fn research_company(&self, company_name: &str) -> Result<crate::features::CompanyResearch, String> {
        let prompt = format!(
            "Research this company and provide:\n1. Description\n2. Culture\n3. Values (comma separated)\n4. Recent news (comma separated)\n5. Typical interview process\n\nCompany: {}",
            company_name
        );
        
        let response = self.ai_manager.generate_text(&prompt).await?;
        
        // Parse the response to extract the structured data
        // In a real implementation, this would be more robust
        let lines: Vec<&str> = response.split('\n').collect();
        
        let description = lines.get(0)
            .map(|s| s.split(':').nth(1).unwrap_or("").trim().to_string())
            .unwrap_or_default();
            
        let culture = lines.get(1)
            .map(|s| s.split(':').nth(1).unwrap_or("").trim().to_string())
            .unwrap_or_default();
            
        let values = lines.get(2)
            .map(|s| s.split(':').nth(1).unwrap_or("").split(',').map(|s| s.trim().to_string()).collect())
            .unwrap_or_default();
            
        let recent_news = lines.get(3)
            .map(|s| s.split(':').nth(1).unwrap_or("").split(',').map(|s| s.trim().to_string()).collect())
            .unwrap_or_default();
            
        let interview_process = lines.get(4)
            .map(|s| s.split(':').nth(1).unwrap_or("").trim().to_string())
            .unwrap_or_default();
        
        Ok(crate::features::CompanyResearch {
            name: company_name.to_string(),
            description,
            culture,
            values,
            recent_news,
            interview_process,
        })
    }
    
    pub fn match_skills(&self, user_skills: &[String], job_skills: &[String]) -> crate::features::SkillMatch {
        let matched: Vec<String> = user_skills.iter()
            .filter(|skill| job_skills.contains(skill))
            .cloned()
            .collect();
        
        let missing: Vec<String> = job_skills.iter()
            .filter(|skill| !user_skills.contains(skill))
            .cloned()
            .collect();
        
        let match_percentage = if job_skills.is_empty() {
            0.0
        } else {
            (matched.len() as f32 / job_skills.len() as f32) * 100.0
        };
        
        crate::features::SkillMatch {
            matched,
            missing,
            match_percentage,
        }
    }
    
    pub async fn prepare_interview(&self, job: &JobListing) -> Result<crate::features::InterviewPreparation, String> {
        let questions = self.ai_manager.generate_interview_questions(&job.description).await?;
        let answers = self.ai_manager.generate_sample_answers(&questions).await?;
        
        Ok(crate::features::InterviewPreparation {
            job_id: job.id.clone(),
            questions,
            answers,
            tips: self.ai_manager.generate_interview_tips(job).await?,
        })
    }
    
    pub async fn generate_thank_you_note(&self, job: &JobListing, interviewer_name: &str, interview_date: &str) -> Result<String, String> {
        let prompt = format!(
            "Write a professional thank-you note to send after an interview. \
            The note should thank the interviewer for their time, express continued interest in the position, \
            and briefly mention something specific discussed in the interview.\n\n\
            Job Title: {}\n\
            Company: {}\n\
            Interviewer: {}\n\
            Interview Date: {}",
            job.title, job.company, interviewer_name, interview_date
        );
        
        self.ai_manager.generate_text(&prompt).await
    }
    
    pub async fn analyze_job_market(&self, query: &str, location: &str) -> Result<crate::features::JobMarketAnalysis, String> {
        let prompt = format!(
            "Analyze the job market for {} in {}. Provide insights on:\n\
            1. Average salary range\n\
            2. In-demand skills\n\
            3. Top companies hiring\n\
            4. Growth trends\n\
            5. Competition level",
            query, location
        );
        
        let response = self.ai_manager.generate_text(&prompt).await?;
        
        // Parse the response to extract structured data
        // In a real implementation, this would be more robust
        let lines: Vec<&str> = response.split('\n').collect();
        
        let salary_range = lines.get(0)
            .and_then(|s| s.split(':').nth(1))
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
            
        let in_demand_skills = lines.get(1)
            .map(|s| s.split(':').nth(1).unwrap_or("").split(',').map(|s| s.trim().to_string()).collect())
            .unwrap_or_default();
            
        let top_companies = lines.get(2)
            .map(|s| s.split(':').nth(1).unwrap_or("").split(',').map(|s| s.trim().to_string()).collect())
            .unwrap_or_default();
            
        let growth_trends = lines.get(3)
            .map(|s| s.split(':').nth(1).unwrap_or("").trim().to_string())
            .unwrap_or_default();
            
        let competition_level = lines.get(4)
            .map(|s| s.split(':').nth(1).unwrap_or("").trim().to_string())
            .unwrap_or_default();
        
        Ok(crate::features::JobMarketAnalysis {
            query: query.to_string(),
            location: location.to_string(),
            salary_range,
            in_demand_skills,
            top_companies,
            growth_trends,
            competition_level,
        })
    }
    
    pub async fn salary_negotiation_tips(&self, job: &JobListing, user_experience: u32) -> Result<String, String> {
        let prompt = format!(
            "Provide salary negotiation tips for a {} position with {} years of experience. \
            Include strategies for discussing compensation, benefits negotiation, and \
            how to respond to lowball offers.\n\n\
            Job Title: {}\n\
            Company: {}\n\
            Salary Range: {}\n\
            User Experience: {} years",
            job.title, user_experience, job.title, job.company, 
            job.salary.as_deref().unwrap_or("Not specified"),
            user_experience
        );
        
        self.ai_manager.generate_text(&prompt).await
    }
    
    pub async fn generate_linkedin_summary(&self, user_profile: &UserInfo) -> Result<String, String> {
        let prompt = format!(
            "Write a compelling LinkedIn summary for a professional with this profile:\n\n\
            Name: {}\n\
            Current Title: {}\n\
            Skills: {}\n\
            Experience: {}\n\
            Education: {}\n\
            Career Goals: {}",
            user_profile.name,
            user_profile.experience.first().map(|e| &e.title).unwrap_or(&"Professional".to_string()),
            user_profile.skills.join(", "),
            user_profile.experience.iter().map(|e| format!("{} at {}", e.title, e.company)).collect::<Vec<_>>().join(", "),
            user_profile.education.iter().map(|e| format!("{} in {}", e.degree, e.field)).collect::<Vec<_>>().join(", "),
            "Seeking new opportunities in my field"
        );
        
        self.ai_manager.generate_text(&prompt).await
    }
    
    pub async fn analyze_company_culture(&self, company_name: &str) -> Result<crate::features::CompanyCultureAnalysis, String> {
        let prompt = format!(
            "Analyze the company culture for {} and provide insights on:\n\
            1. Work environment\n\
            2. Company values (comma separated)\n\
            3. Employee satisfaction level\n\
            4. Diversity and inclusion efforts\n\
            5. Work-life balance\n\
            6. Growth opportunities",
            company_name
        );
        
        let response = self.ai_manager.generate_text(&prompt).await?;
        
        // Parse the response to extract structured data
        // In a real implementation, this would be more robust
        let lines: Vec<&str> = response.split('\n').collect();
        
        let work_environment = lines.get(0)
            .and_then(|s| s.split(':').nth(1))
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
            
        let values = lines.get(1)
            .map(|s| s.split(':').nth(1).unwrap_or("").split(',').map(|s| s.trim().to_string()).collect())
            .unwrap_or_default();
            
        let employee_satisfaction = lines.get(2)
            .and_then(|s| s.split(':').nth(1))
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
            
        let diversity_inclusion = lines.get(3)
            .and_then(|s| s.split(':').nth(1))
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
            
        let work_life_balance = lines.get(4)
            .and_then(|s| s.split(':').nth(1))
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
            
        let growth_opportunities = lines.get(5)
            .and_then(|s| s.split(':').nth(1))
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
        
        Ok(crate::features::CompanyCultureAnalysis {
            company: company_name.to_string(),
            work_environment,
            values,
            employee_satisfaction,
            diversity_inclusion,
            work_life_balance,
            growth_opportunities,
        })
    }
}
