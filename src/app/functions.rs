use crate::app::tracking::{ApplicationRecord, ApplicationStatus};
use chrono::{DateTime, Utc, Duration};

pub fn get_upcoming_follow_ups(records: &[ApplicationRecord]) -> Vec<&ApplicationRecord> {
    let now = Utc::now();
    let tomorrow = now + Duration::days(1);
    
    records
        .iter()
        .filter(|record| {
            if let Some(follow_up_date) = record.follow_up_date {
                follow_up_date > now && follow_up_date <= tomorrow
            } else {
                false
            }
        })
        .collect()
}

pub fn get_applications_by_status(records: &[ApplicationRecord], status: ApplicationStatus) -> Vec<&ApplicationRecord> {
    records
        .iter()
        .filter(|record| record.status == status)
        .collect()
}

pub fn get_salary_statistics(records: &[ApplicationRecord]) -> SalaryStatistics {
    let mut salaries = Vec::new();
    
    for record in records {
        if let Some(pay_str) = &record.pay {
            // Parse salary string to extract numeric value
            if let Some(salary) = parse_salary(pay_str) {
                salaries.push(salary);
            }
        }
    }
    
    if salaries.is_empty() {
        return SalaryStatistics::default();
    }
    
    salaries.sort();
    let count = salaries.len();
    let sum = salaries.iter().sum::<f32>();
    let average = sum / count as f32;
    let median = if count % 2 == 0 {
        (salaries[count / 2 - 1] + salaries[count / 2]) / 2.0
    } else {
        salaries[count / 2]
    };
    let min = salaries[0];
    let max = salaries[count - 1];
    
    SalaryStatistics {
        average,
        median,
        min,
        max,
        count,
    }
}

fn parse_salary(pay_str: &str) -> Option<f32> {
    // Extract numeric value from salary string
    // This is a simplified implementation
    let digits: String = pay_str.chars()
        .filter(|c| c.is_digit(10) || *c == '.' || *c == ',')
        .collect();
    
    digits.replace(',', "").parse().ok()
}

pub fn generate_follow_up_email(record: &ApplicationRecord) -> String {
    format!(
        "Subject: Follow Up: Application for {} Position\n\n\
        Dear Hiring Manager,\n\n\
        I hope this email finds you well. \
        I applied for the {} position at {} on {} and wanted to follow up on my application. \
        I remain very interested in this opportunity and believe my skills and experience make me a strong candidate.\n\n\
        I would appreciate any updates you can provide regarding the status of my application. \
        Please let me know if there is any additional information I can provide.\n\n\
        Thank you for your time and consideration.\n\n\
        Sincerely,\n\
        [Your Name]",
        record.job_title,
        record.job_title,
        record.company,
        record.date_applied.format("%Y-%m-%d")
    )
}

pub fn generate_thank_you_email(record: &ApplicationRecord, interviewer_name: &str) -> String {
    format!(
        "Subject: Thank You - {} Interview\n\n\
        Dear {},\n\n\
        Thank you so much for taking the time to interview me for the {} position at {}. \
        I enjoyed learning more about the role and the company, and I'm very excited about this opportunity.\n\n\
        Our conversation reinforced my interest in this position, and I'm confident that my skills \
        would allow me to make a significant contribution to your team.\n\n\
        Please don't hesitate to contact me if you need any additional information. \
        I look forward to hearing from you about the next steps.\n\n\
        Sincerely,\n\
        [Your Name]",
        record.job_title,
        interviewer_name,
        record.job_title,
        record.company
    )
}

#[derive(Debug, Default)]
pub struct SalaryStatistics {
    pub average: f32,
    pub median: f32,
    pub min: f32,
    pub max: f32,
    pub count: usize,
}
