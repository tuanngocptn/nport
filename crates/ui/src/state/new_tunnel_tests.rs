use super::*;

#[test]
fn a_blank_port_is_empty() {
    assert_eq!(check_port(""), PortCheck::Empty);
    assert_eq!(check_port("   "), PortCheck::Empty);
}

#[test]
fn a_port_is_trimmed() {
    assert_eq!(check_port("  8080 "), PortCheck::Ok(8080));
    assert_eq!(check_port("3000"), PortCheck::Ok(3000));
    assert_eq!(check_port("1"), PortCheck::Ok(1));
    assert_eq!(check_port("65535"), PortCheck::Ok(65535));
}

#[test]
fn trailing_junk_or_a_fraction_is_not_a_number() {
    for input in ["3000abc", "80.5", "abc", "inf", "NaN"] {
        assert_eq!(check_port(input), PortCheck::NotANumber, "{input}");
    }
}

#[test]
fn zero_negative_and_too_large_are_out_of_range() {
    for input in ["0", "65536", "-1", "99999999999999999999"] {
        assert_eq!(check_port(input), PortCheck::OutOfRange, "{input}");
    }
}

#[test]
fn a_blank_subdomain_is_generated() {
    assert_eq!(check_requested_subdomain(""), SubdomainCheck::Generated);
    assert_eq!(check_requested_subdomain("  "), SubdomainCheck::Generated);
}

#[test]
fn a_subdomain_is_normalized() {
    assert_eq!(
        check_requested_subdomain("MyApp"),
        SubdomainCheck::Ok("myapp".into())
    );
    assert_eq!(
        check_requested_subdomain("myapp.nport.link"),
        SubdomainCheck::Ok("myapp".into())
    );
}

#[test]
fn bad_subdomains_say_why() {
    for (input, reason) in [
        ("ab", RejectionReason::TooShort),
        ("-nope", RejectionReason::LeadingOrTrailingHyphen),
        ("my app", RejectionReason::InvalidCharacters),
    ] {
        assert_eq!(
            check_requested_subdomain(input),
            SubdomainCheck::Rejected(reason),
            "{input}"
        );
    }
    assert!(matches!(
        check_requested_subdomain("www"),
        SubdomainCheck::Rejected(_)
    ));
}

#[test]
fn every_rejection_has_its_own_hint() {
    let reasons = [
        RejectionReason::Empty,
        RejectionReason::TooShort,
        RejectionReason::TooLong,
        RejectionReason::InvalidCharacters,
        RejectionReason::LeadingOrTrailingHyphen,
        RejectionReason::DoubleHyphenPrefix,
        RejectionReason::Reserved,
        RejectionReason::ReservedPrefix,
    ];
    let mut keys: Vec<Key> = reasons.into_iter().map(reject_key).collect();
    keys.dedup();
    assert_eq!(keys.len(), reasons.len());
}

#[test]
fn start_needs_a_valid_port_and_a_name_that_is_not_rejected() {
    assert!(can_start("3000", ""));
    assert!(can_start("3000", "myapp"));
    assert!(!can_start("", "myapp"));
    assert!(!can_start("0", ""));
    assert!(!can_start("3000", "ab"));
}

#[test]
fn the_equivalent_command_mirrors_the_form() {
    assert_eq!(
        equivalent_command("80", " 192.168.1.42 ", "", None, None),
        "nport 80 --host 192.168.1.42"
    );
    assert_eq!(
        equivalent_command("3000", "localhost", "", None, None),
        "nport 3000",
        "localhost is the default and says nothing"
    );
    assert_eq!(equivalent_command("3000", "", "", None, None), "nport 3000");
    assert_eq!(
        equivalent_command("3000", "", "myapp", None, None),
        "nport 3000 -s myapp"
    );
    assert_eq!(
        equivalent_command("", "", "myapp", None, None),
        "nport <port> -s myapp"
    );
    assert_eq!(
        equivalent_command("abc", "", " myapp ", None, None),
        "nport <port> -s myapp"
    );
    assert_eq!(
        equivalent_command("3000", "", "", Some("http://localhost:8787"), None),
        "nport 3000 --backend http://localhost:8787"
    );
    assert_eq!(
        equivalent_command("3000", "", "myapp", None, Some("https://gw.nport.online")),
        "nport 3000 -s myapp --registry https://gw.nport.online"
    );
    assert_eq!(
        equivalent_command("3000", "", "", Some(""), Some("")),
        "nport 3000"
    );
}

#[test]
fn the_equivalent_command_keeps_the_raw_name() {
    assert_eq!(
        equivalent_command("3000", "", "MyApp", None, None),
        "nport 3000 -s MyApp"
    );
}

#[test]
fn a_suggested_name_passes_the_contract_and_differs_each_time() {
    let names: std::collections::HashSet<String> =
        (0..200).filter_map(|_| suggested_subdomain()).collect();
    assert_eq!(
        names.len(),
        200,
        "64 random bits should not repeat in 200 draws"
    );
    for name in &names {
        assert_eq!(name.len(), 13, "{name}");
        assert_eq!(
            check_requested_subdomain(name),
            SubdomainCheck::Ok(name.clone()),
            "{name}"
        );
    }
}

#[test]
fn limits_summary_names_each_limit_the_server_reported() {
    assert_eq!(
        limits_summary(Lang::En, Some(14_400_000), Some(3), Some(20)).as_deref(),
        Some("4h per tunnel · 3 at once · 20 per hour")
    );
    assert_eq!(
        limits_summary(Lang::Vi, Some(5_400_000), Some(3), None).as_deref(),
        Some("1h 30m mỗi tunnel · 3 cùng lúc")
    );
}

#[test]
fn limits_summary_says_no_time_limit_for_zero_and_nothing_when_all_unknown() {
    assert_eq!(
        limits_summary(Lang::En, Some(0), None, Some(100)).as_deref(),
        Some("no time limit · 100 per hour")
    );
    assert_eq!(limits_summary(Lang::En, None, None, None), None);
    assert_eq!(
        limits_summary(Lang::En, Some(1_800_000), None, None).as_deref(),
        Some("30m per tunnel")
    );
}
