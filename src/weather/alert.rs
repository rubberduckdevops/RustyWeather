use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertsResponse {
    pub features: Vec<AlertFeature>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertFeature {
    pub id: String,
    pub properties: AlertProperties,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertProperties {
    #[serde(rename = "areaDesc")]
    pub area_description: String,
    pub event: Option<String>,
    pub severity: String,
    pub status: String,
    #[serde(rename = "messageType")]
    pub message_type: String,
    pub headline: String, 
    pub description: String, 
    pub instruction: Option<String>, 
    pub response: Option<String>
}

pub trait PrintData {
    fn print_data(&self);
}


impl PrintData for AlertProperties {
    fn print_data(&self) {
        println!("Area: {}", self.area_description);
        println!("Event: {:?}", self.event);
        println!("Severity: {}", self.severity);
        println!("Status: {}", self.status);
        println!("Message Type: {}", self.message_type);
        println!("Headline: {:?}", self.headline);
        println!("Description: {:?}", self.description);
        println!("Instruction: {:?}", self.instruction);
        println!("Response: {:?}", self.response);
        println!("----")
    }
}