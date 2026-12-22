//! HTML extraction for schema.org JobPosting JSON-LD script elements.

use crate::{extract_job_posting, ExtractError, JobPosting, MAX_HTML_BYTES};
use scraper::{Html, Selector};
use serde_json::Value;

/// Extracts all JobPosting records from JSON-LD script elements in supplied HTML.
///
/// Malformed JSON-LD fails closed rather than silently returning partial results.
/// Non-JSON-LD scripts are ignored. The source URL is validated by the core
/// extractor for every returned posting.
pub fn extract_job_postings_from_html(
    html: &str,
    source_url: &str,
) -> Result<Vec<JobPosting>, ExtractError> {
    if html.len() > MAX_HTML_BYTES {
        return Err(ExtractError::HtmlTooLarge {
            actual: html.len(),
            maximum: MAX_HTML_BYTES,
        });
    }

    let document = Html::parse_document(html);
    let selector = Selector::parse("script[type]").expect("static script selector is valid");
    let mut postings = Vec::new();

    for script in document.select(&selector) {
        let Some(content_type) = script.value().attr("type") else {
            continue;
        };
        let media_type = content_type.split(';').next().unwrap_or_default().trim();
        if !media_type.eq_ignore_ascii_case("application/ld+json") {
            continue;
        }

        let json: Value =
            serde_json::from_str(&script.inner_html()).map_err(|_| ExtractError::InvalidJsonLd)?;
        let mut candidates = Vec::new();
        collect_job_postings(&json, &mut candidates);
        for candidate in candidates {
            postings.push(extract_job_posting(candidate, source_url)?);
        }
    }

    if postings.is_empty() {
        return Err(ExtractError::NotJobPosting);
    }
    Ok(postings)
}

fn is_job_posting(value: &Value) -> bool {
    let is_name = |name: &str| {
        matches!(
            name,
            "JobPosting"
                | "https://schema.org/JobPosting"
                | "http://schema.org/JobPosting"
                | "https://schema.org#JobPosting"
                | "http://schema.org#JobPosting"
        )
    };
    match value.get("@type") {
        Some(Value::String(name)) => is_name(name),
        Some(Value::Array(names)) => names.iter().any(|name| name.as_str().is_some_and(is_name)),
        _ => false,
    }
}

fn collect_job_postings<'a>(value: &'a Value, output: &mut Vec<&'a Value>) {
    match value {
        Value::Array(values) => {
            for value in values {
                collect_job_postings(value, output);
            }
        }
        Value::Object(object) => {
            if is_job_posting(value) {
                output.push(value);
            } else if let Some(graph) = object.get("@graph") {
                collect_job_postings(graph, output);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const SOURCE: &str = "https://careers.example.com/jobs";

    fn posting(title: &str) -> Value {
        json!({
            "@context": "https://schema.org",
            "@type": "https://schema.org/JobPosting",
            "title": title,
            "hiringOrganization": { "@type": "Organization", "name": "Example Systems" },
            "jobLocationType": "TELECOMMUTE",
            "applicantLocationRequirements": { "@type": "Country", "name": "United States" }
        })
    }

    fn script(document: &Value) -> String {
        format!("<script type=\"application/ld+json\">{document}</script>")
    }

    #[test]
    fn extracts_job_posting_from_html_script() {
        let html = script(&posting("Senior Systems Engineer"));
        let result = extract_job_postings_from_html(&html, SOURCE).unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].title, "Senior Systems Engineer");
    }

    #[test]
    fn extracts_multiple_postings_across_scripts_and_graphs() {
        let graph = json!({ "@graph": [
            posting("Platform Engineer"),
            posting("Infrastructure Engineer")
        ]});
        let html = format!("{}{}", script(&graph), script(&posting("Systems Engineer")));
        let result = extract_job_postings_from_html(&html, SOURCE).unwrap();
        assert_eq!(
            result
                .iter()
                .map(|job| job.title.as_str())
                .collect::<Vec<_>>(),
            [
                "Platform Engineer",
                "Infrastructure Engineer",
                "Systems Engineer"
            ]
        );
    }

    #[test]
    fn ignores_non_json_ld_scripts() {
        let html = format!(
            "<script type=\"application/javascript\">not json</script>{}",
            script(&posting("Systems Engineer"))
        );
        assert_eq!(
            extract_job_postings_from_html(&html, SOURCE).unwrap().len(),
            1
        );
    }

    #[test]
    fn malformed_json_ld_fails_closed() {
        let html = "<script type=\"application/ld+json\">{ malformed }</script>";
        assert_eq!(
            extract_job_postings_from_html(html, SOURCE),
            Err(ExtractError::InvalidJsonLd)
        );
    }

    #[test]
    fn returns_not_job_posting_when_no_posting_is_present() {
        let html = script(&json!({ "@type": "Organization", "name": "Example" }));
        assert_eq!(
            extract_job_postings_from_html(&html, SOURCE),
            Err(ExtractError::NotJobPosting)
        );
    }

    #[test]
    fn rejects_html_larger_than_the_configured_byte_limit_before_parsing() {
        let html = "x".repeat(MAX_HTML_BYTES + 1);
        assert_eq!(
            extract_job_postings_from_html(&html, SOURCE),
            Err(ExtractError::HtmlTooLarge {
                actual: MAX_HTML_BYTES + 1,
                maximum: MAX_HTML_BYTES,
            })
        );
    }

    #[test]
    fn accepts_html_at_the_configured_byte_limit() {
        let mut html = script(&posting("Systems Engineer"));
        html.push_str(&" ".repeat(MAX_HTML_BYTES - html.len()));
        assert_eq!(
            extract_job_postings_from_html(&html, SOURCE).unwrap().len(),
            1
        );
    }

    #[test]
    fn validates_source_url_before_returning_records() {
        let html = script(&posting("Systems Engineer"));
        assert_eq!(
            extract_job_postings_from_html(&html, "http://careers.example.com/jobs"),
            Err(ExtractError::InvalidJsonLd)
        );
    }
}
