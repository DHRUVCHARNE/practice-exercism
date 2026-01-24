use std::fmt;

#[derive(Debug,PartialEq,Eq)]
pub struct Clock{
    hours:i32,
    minutes:i32
}

impl Clock {
    pub fn new(hours:i32,minutes:i32) -> Self {
        let total_minutes = hours*60+minutes;
        Self::from_total_minutes(total_minutes)
    }
    pub fn add_minutes(&self,minutes:i32) -> Self {
        let total_minutes = self.hours*60 + self.minutes + minutes;
        Self::from_total_minutes(total_minutes)
    }
    fn from_total_minutes(total_minutes:i32) -> Self {
        let minutes_in_day = 24*60;
        let mut total = total_minutes % minutes_in_day;
        if total<0 {
            total+=minutes_in_day;
        }
        let hours = total/60;
        let minutes=total%60;
        Clock {hours,minutes}
    }
}

impl fmt::Display for Clock {
    fn fmt(&self,f:&mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f,"{:02}:{:02}",self.hours,self.minutes)
    }
}
