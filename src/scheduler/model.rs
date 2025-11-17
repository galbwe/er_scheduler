use chrono::{Duration, NaiveDate};

#[derive(Debug)]
enum PreferenceType {
    RequestOn,
    RequestOff,
}

#[derive(Debug)]
struct Preference {
    date: NaiveDate,
    time: ShiftTime,
    preference_type: PreferenceType,
}

#[derive(Debug)]
struct Employee {
    name: String,
    preferences: Vec<Preference>,
}

impl Employee {
    fn new(name: String) -> Self {
        return Self {
            name,
            preferences: Vec::new(),
        };
    }

    fn add_preference(&mut self, preference: Preference) {
        self.preferences.push(preference);
    }
}

#[derive(Debug)]
enum ShiftTime {
    Morning,
    Evening,
    Night,
}

#[derive(Debug)]
struct Shift {
    date: NaiveDate,
    time: ShiftTime,
    demand: i32,
}

impl Shift {
    fn new(date: NaiveDate, time: ShiftTime, demand: i32) -> Self {
        if demand < 0 {
            panic!("Demand cannot be negative!")
        }
        return Self { date, time, demand };
    }
}

#[derive(Debug)]
pub struct SchedulingProblem {
    start_date: NaiveDate,
    end_date: NaiveDate,
    shifts: Vec<Shift>,
    employees: Vec<Employee>,
}

impl SchedulingProblem {
    pub fn new(start_date: NaiveDate, end_date: NaiveDate) -> Self {
        if start_date > end_date {
            panic!("start_date cannot be before end_date")
        }
        let mut shifts = Vec::new();

        // enumerate shifts for each day in the schedule
        let mut date = start_date.clone();
        while date <= end_date {
            shifts.extend([
                Shift::new(date, ShiftTime::Morning, 0),
                Shift::new(date, ShiftTime::Evening, 0),
                Shift::new(date, ShiftTime::Night, 0),
            ]);
            date = date + Duration::days(1);
        }

        let employees = Vec::new();
        return Self {
            start_date,
            end_date,
            shifts,
            employees,
        };
    }

    pub fn add_employee(&mut self, employee: Employee) {
        self.employees.push(employee);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> SchedulingProblem {
        let start_date = NaiveDate::from_ymd_opt(2025, 12, 1).unwrap();
        let end_date = NaiveDate::from_ymd_opt(2025, 12, 3).unwrap();
        return SchedulingProblem::new(start_date, end_date);
    }

    #[test]
    fn it_has_the_correct_number_of_shifts() {
        let problem = setup();
        assert_eq!(problem.shifts.len(), 9)
    }

    #[test]
    fn it_has_no_employees_when_created() {
        let problem = setup();
        assert_eq!(problem.employees.len(), 0)
    }

    #[test]
    fn it_can_add_employees() {
        let mut problem = setup();
        let employee = Employee::new("Jacob Brown".to_string());
        problem.add_employee(employee);
        assert_eq!(problem.employees.len(), 1)
    }
}
