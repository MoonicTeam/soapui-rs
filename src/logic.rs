use crate::types::{ArgType, LuaArgEntry};
use bsoap::{
    Envelope, EnvelopeResponse, SoapBodyContent, SoapHeader, SoapResponseBody, SoapResult,
    SuccessType, LuaValue,
};
use reqwest::Client;
use std::time::Duration;

pub fn convert_args(args: &[LuaArgEntry]) -> Vec<LuaValue> {
    args.iter()
        .map(|arg| match arg.arg_type {
            ArgType::String => LuaValue {
                valuetype: "LUA_TSTRING".to_string(),
                value: Some(arg.value.clone()),
                table: None,
            },
            ArgType::Number => LuaValue {
                valuetype: "LUA_TNUMBER".to_string(),
                value: Some(arg.value.clone()),
                table: None,
            },
            ArgType::Boolean => LuaValue {
                valuetype: "LUA_TBOOLEAN".to_string(),
                value: Some(arg.value.to_lowercase()),
                table: None,
            },
        })
        .collect()
}

pub async fn send_soap_request(
    host: &str,
    port: i32,
    body: SoapBodyContent,
    ns1: String,
) -> (SoapResult, Duration) {
    let envelope = Envelope {
        soapenv: "http://schemas.xmlsoap.org/soap/envelope/".to_string(),
        ns1,
        header: SoapHeader,
        body,
    };

    let xml = match yaserde::ser::to_string(&envelope) {
        Ok(xml) => xml,
        Err(_) => {
            return (SoapResult::ConnectionError, Duration::from_secs(0));
        }
    };

    let url = format!("http://{}:{}/", host, port);
    let client = Client::builder()
        .timeout(Duration::from_secs(10))
        .build()
        .unwrap_or_default();

    let start = std::time::Instant::now();
    let response = match client
        .post(&url)
        .header("Content-Type", "text/xml")
        .body(xml)
        .send()
        .await
    {
        Ok(resp) => resp,
        Err(_) => {
            return (SoapResult::ConnectionError, start.elapsed());
        }
    };

    let duration = start.elapsed();

    if response.status().is_success() {
        match response.text().await {
            Ok(text) => {
                if text.is_empty() {
                    (SoapResult::Success(SuccessType::NoResult), duration)
                } else {
                    (SoapResult::Success(SuccessType::WithResult(text)), duration)
                }
            }
            Err(_) => (SoapResult::ConnectionError, duration),
        }
    } else if response.status().as_u16() == 500 {
        (SoapResult::InternalServerError, duration)
    } else if response.status().as_u16() == 400 {
        (SoapResult::BadRequest, duration)
    } else {
        (SoapResult::ConnectionError, duration)
    }
}

pub fn parse_response(xml: &str) -> Option<String> {
    let envelope = match yaserde::de::from_str::<EnvelopeResponse>(xml.trim()) {
        Ok(e) => e,
        Err(_) => return None,
    };

    match envelope.body {
        SoapResponseBody::HelloWorldResponse(r) => {
            r.result.map(|s| format!("HelloWorld Result: {}", s))
        }
        SoapResponseBody::GetVersionResponse(r) => r.result.map(|s| format!("Version: {}", s)),
        SoapResponseBody::OpenJobResponse(r) => {
            Some(format!("OpenJob Result: {}", format_lua_values(&r.result.lua_values)))
        }
        SoapResponseBody::OpenJobExResponse(r) => {
            Some(format!("OpenJobEx Result: {}", format_lua_values(&r.result.lua_values)))
        }
        SoapResponseBody::BatchJobResponse(r) => {
            Some(format!("BatchJob Result: {}", format_lua_values(&r.result.lua_values)))
        }
        SoapResponseBody::BatchJobExResponse(r) => r.result.map(|args| {
            format!("BatchJobEx Result: {}", format_lua_values(&args.lua_values))
        }),
        SoapResponseBody::CloseJobResponse(r) => r.result.map(|s| format!("CloseJob Result: {}", s)),
        SoapResponseBody::ExecuteResponse(r) => {
            Some(format!("Execute Result: {}", format_lua_values(&r.result.lua_values)))
        }
    }
}

pub fn extract_first_lua_return(xml: &str) -> Option<String> {
    let envelope = match yaserde::de::from_str::<EnvelopeResponse>(xml.trim()) {
        Ok(e) => e,
        Err(_) => return None,
    };

    match envelope.body {
        SoapResponseBody::BatchJobExResponse(r) => {
            if let Some(args) = r.result {
                if let Some(first) = args.lua_values.first() {
                    return first.value.clone();
                }
            }
            None
        }
        _ => None,
    }
}

fn format_lua_values(values: &[LuaValue]) -> String {
    if values.is_empty() {
        return "[]".to_string();
    }
    let formatted: Vec<String> = values.iter().map(format_lua_value).collect();
    format!("[ {} ]", formatted.join(", "))
}

fn format_lua_value(val: &LuaValue) -> String {
    match val.valuetype.as_str() {
        "LUA_TSTRING" => format!("\"{}\"", val.value.as_deref().unwrap_or("")),
        "LUA_TNUMBER" => val.value.as_deref().unwrap_or("0").to_string(),
        "LUA_TBOOLEAN" => val.value.as_deref().unwrap_or("false").to_string(),
        "LUA_TNIL" => "nil".to_string(),
        _ => format!("Unknown({})", val.valuetype),
    }
}
