use std::collections::BTreeMap;

// Relative attack guidance, not instrument-independent loudness or dynamic markings.
const VELOCITY_OPTIONS: &[(u8, &str)] = &[
    (
        1,
        "1. Very delicate attack; use for a hushed gesture or the quiet end of a release. Minimum nonzero attack; choose only when the gentlest available touch fits.",
    ),
    (
        2,
        "2. Very delicate attack; use for a hushed gesture or the quiet end of a release. Choose for one velocity step more strength than 1, or one less than 3, when shaping the recent dynamic contour.",
    ),
    (
        3,
        "3. Very delicate attack; use for a hushed gesture or the quiet end of a release. Choose for one velocity step more strength than 2, or one less than 4, when shaping the recent dynamic contour.",
    ),
    (
        4,
        "4. Very delicate attack; use for a hushed gesture or the quiet end of a release. Choose for one velocity step more strength than 3, or one less than 5, when shaping the recent dynamic contour.",
    ),
    (
        5,
        "5. Very delicate attack; use for a hushed gesture or the quiet end of a release. Choose for one velocity step more strength than 4, or one less than 6, when shaping the recent dynamic contour.",
    ),
    (
        6,
        "6. Very delicate attack; use for a hushed gesture or the quiet end of a release. Choose for one velocity step more strength than 5, or one less than 7, when shaping the recent dynamic contour.",
    ),
    (
        7,
        "7. Very delicate attack; use for a hushed gesture or the quiet end of a release. Choose for one velocity step more strength than 6, or one less than 8, when shaping the recent dynamic contour.",
    ),
    (
        8,
        "8. Very delicate attack; use for a hushed gesture or the quiet end of a release. Choose for one velocity step more strength than 7, or one less than 9, when shaping the recent dynamic contour.",
    ),
    (
        9,
        "9. Very delicate attack; use for a hushed gesture or the quiet end of a release. Choose for one velocity step more strength than 8, or one less than 10, when shaping the recent dynamic contour.",
    ),
    (
        10,
        "10. Very delicate attack; use for a hushed gesture or the quiet end of a release. Choose for one velocity step more strength than 9, or one less than 11, when shaping the recent dynamic contour.",
    ),
    (
        11,
        "11. Very delicate attack; use for a hushed gesture or the quiet end of a release. Choose for one velocity step more strength than 10, or one less than 12, when shaping the recent dynamic contour.",
    ),
    (
        12,
        "12. Very delicate attack; use for a hushed gesture or the quiet end of a release. Choose for one velocity step more strength than 11, or one less than 13, when shaping the recent dynamic contour.",
    ),
    (
        13,
        "13. Very delicate attack; use for a hushed gesture or the quiet end of a release. Choose for one velocity step more strength than 12, or one less than 14, when shaping the recent dynamic contour.",
    ),
    (
        14,
        "14. Very delicate attack; use for a hushed gesture or the quiet end of a release. Choose for one velocity step more strength than 13, or one less than 15, when shaping the recent dynamic contour.",
    ),
    (
        15,
        "15. Very delicate attack; use for a hushed gesture or the quiet end of a release. Choose for one velocity step more strength than 14, or one less than 16, when shaping the recent dynamic contour.",
    ),
    (
        16,
        "16. Very delicate attack; use for a hushed gesture or the quiet end of a release. Choose for one velocity step more strength than 15, or one less than 17, when shaping the recent dynamic contour.",
    ),
    (
        17,
        "17. Delicate attack; use for a subdued continuation or light ornament. Choose for one velocity step more strength than 16, or one less than 18, when shaping the recent dynamic contour.",
    ),
    (
        18,
        "18. Delicate attack; use for a subdued continuation or light ornament. Choose for one velocity step more strength than 17, or one less than 19, when shaping the recent dynamic contour.",
    ),
    (
        19,
        "19. Delicate attack; use for a subdued continuation or light ornament. Choose for one velocity step more strength than 18, or one less than 20, when shaping the recent dynamic contour.",
    ),
    (
        20,
        "20. Delicate attack; use for a subdued continuation or light ornament. Choose for one velocity step more strength than 19, or one less than 21, when shaping the recent dynamic contour.",
    ),
    (
        21,
        "21. Delicate attack; use for a subdued continuation or light ornament. Choose for one velocity step more strength than 20, or one less than 22, when shaping the recent dynamic contour.",
    ),
    (
        22,
        "22. Delicate attack; use for a subdued continuation or light ornament. Choose for one velocity step more strength than 21, or one less than 23, when shaping the recent dynamic contour.",
    ),
    (
        23,
        "23. Delicate attack; use for a subdued continuation or light ornament. Choose for one velocity step more strength than 22, or one less than 24, when shaping the recent dynamic contour.",
    ),
    (
        24,
        "24. Delicate attack; use for a subdued continuation or light ornament. Choose for one velocity step more strength than 23, or one less than 25, when shaping the recent dynamic contour.",
    ),
    (
        25,
        "25. Delicate attack; use for a subdued continuation or light ornament. Choose for one velocity step more strength than 24, or one less than 26, when shaping the recent dynamic contour.",
    ),
    (
        26,
        "26. Delicate attack; use for a subdued continuation or light ornament. Choose for one velocity step more strength than 25, or one less than 27, when shaping the recent dynamic contour.",
    ),
    (
        27,
        "27. Delicate attack; use for a subdued continuation or light ornament. Choose for one velocity step more strength than 26, or one less than 28, when shaping the recent dynamic contour.",
    ),
    (
        28,
        "28. Delicate attack; use for a subdued continuation or light ornament. Choose for one velocity step more strength than 27, or one less than 29, when shaping the recent dynamic contour.",
    ),
    (
        29,
        "29. Delicate attack; use for a subdued continuation or light ornament. Choose for one velocity step more strength than 28, or one less than 30, when shaping the recent dynamic contour.",
    ),
    (
        30,
        "30. Delicate attack; use for a subdued continuation or light ornament. Choose for one velocity step more strength than 29, or one less than 31, when shaping the recent dynamic contour.",
    ),
    (
        31,
        "31. Delicate attack; use for a subdued continuation or light ornament. Choose for one velocity step more strength than 30, or one less than 32, when shaping the recent dynamic contour.",
    ),
    (
        32,
        "32. Delicate attack; use for a subdued continuation or light ornament. Choose for one velocity step more strength than 31, or one less than 33, when shaping the recent dynamic contour.",
    ),
    (
        33,
        "33. Soft attack; use for a gentle phrase or easing away from an accent. Choose for one velocity step more strength than 32, or one less than 34, when shaping the recent dynamic contour.",
    ),
    (
        34,
        "34. Soft attack; use for a gentle phrase or easing away from an accent. Choose for one velocity step more strength than 33, or one less than 35, when shaping the recent dynamic contour.",
    ),
    (
        35,
        "35. Soft attack; use for a gentle phrase or easing away from an accent. Choose for one velocity step more strength than 34, or one less than 36, when shaping the recent dynamic contour.",
    ),
    (
        36,
        "36. Soft attack; use for a gentle phrase or easing away from an accent. Choose for one velocity step more strength than 35, or one less than 37, when shaping the recent dynamic contour.",
    ),
    (
        37,
        "37. Soft attack; use for a gentle phrase or easing away from an accent. Choose for one velocity step more strength than 36, or one less than 38, when shaping the recent dynamic contour.",
    ),
    (
        38,
        "38. Soft attack; use for a gentle phrase or easing away from an accent. Choose for one velocity step more strength than 37, or one less than 39, when shaping the recent dynamic contour.",
    ),
    (
        39,
        "39. Soft attack; use for a gentle phrase or easing away from an accent. Choose for one velocity step more strength than 38, or one less than 40, when shaping the recent dynamic contour.",
    ),
    (
        40,
        "40. Soft attack; use for a gentle phrase or easing away from an accent. Choose for one velocity step more strength than 39, or one less than 41, when shaping the recent dynamic contour.",
    ),
    (
        41,
        "41. Soft attack; use for a gentle phrase or easing away from an accent. Choose for one velocity step more strength than 40, or one less than 42, when shaping the recent dynamic contour.",
    ),
    (
        42,
        "42. Soft attack; use for a gentle phrase or easing away from an accent. Choose for one velocity step more strength than 41, or one less than 43, when shaping the recent dynamic contour.",
    ),
    (
        43,
        "43. Soft attack; use for a gentle phrase or easing away from an accent. Choose for one velocity step more strength than 42, or one less than 44, when shaping the recent dynamic contour.",
    ),
    (
        44,
        "44. Soft attack; use for a gentle phrase or easing away from an accent. Choose for one velocity step more strength than 43, or one less than 45, when shaping the recent dynamic contour.",
    ),
    (
        45,
        "45. Soft attack; use for a gentle phrase or easing away from an accent. Choose for one velocity step more strength than 44, or one less than 46, when shaping the recent dynamic contour.",
    ),
    (
        46,
        "46. Soft attack; use for a gentle phrase or easing away from an accent. Choose for one velocity step more strength than 45, or one less than 47, when shaping the recent dynamic contour.",
    ),
    (
        47,
        "47. Soft attack; use for a gentle phrase or easing away from an accent. Choose for one velocity step more strength than 46, or one less than 48, when shaping the recent dynamic contour.",
    ),
    (
        48,
        "48. Soft attack; use for a gentle phrase or easing away from an accent. Choose for one velocity step more strength than 47, or one less than 49, when shaping the recent dynamic contour.",
    ),
    (
        49,
        "49. Moderate attack; use for a restrained melodic statement. Choose for one velocity step more strength than 48, or one less than 50, when shaping the recent dynamic contour.",
    ),
    (
        50,
        "50. Moderate attack; use for a restrained melodic statement. Choose for one velocity step more strength than 49, or one less than 51, when shaping the recent dynamic contour.",
    ),
    (
        51,
        "51. Moderate attack; use for a restrained melodic statement. Choose for one velocity step more strength than 50, or one less than 52, when shaping the recent dynamic contour.",
    ),
    (
        52,
        "52. Moderate attack; use for a restrained melodic statement. Choose for one velocity step more strength than 51, or one less than 53, when shaping the recent dynamic contour.",
    ),
    (
        53,
        "53. Moderate attack; use for a restrained melodic statement. Choose for one velocity step more strength than 52, or one less than 54, when shaping the recent dynamic contour.",
    ),
    (
        54,
        "54. Moderate attack; use for a restrained melodic statement. Choose for one velocity step more strength than 53, or one less than 55, when shaping the recent dynamic contour.",
    ),
    (
        55,
        "55. Moderate attack; use for a restrained melodic statement. Choose for one velocity step more strength than 54, or one less than 56, when shaping the recent dynamic contour.",
    ),
    (
        56,
        "56. Moderate attack; use for a restrained melodic statement. Choose for one velocity step more strength than 55, or one less than 57, when shaping the recent dynamic contour.",
    ),
    (
        57,
        "57. Moderate attack; use for a restrained melodic statement. Choose for one velocity step more strength than 56, or one less than 58, when shaping the recent dynamic contour.",
    ),
    (
        58,
        "58. Moderate attack; use for a restrained melodic statement. Choose for one velocity step more strength than 57, or one less than 59, when shaping the recent dynamic contour.",
    ),
    (
        59,
        "59. Moderate attack; use for a restrained melodic statement. Choose for one velocity step more strength than 58, or one less than 60, when shaping the recent dynamic contour.",
    ),
    (
        60,
        "60. Moderate attack; use for a restrained melodic statement. Choose for one velocity step more strength than 59, or one less than 61, when shaping the recent dynamic contour.",
    ),
    (
        61,
        "61. Moderate attack; use for a restrained melodic statement. Choose for one velocity step more strength than 60, or one less than 62, when shaping the recent dynamic contour.",
    ),
    (
        62,
        "62. Moderate attack; use for a restrained melodic statement. Choose for one velocity step more strength than 61, or one less than 63, when shaping the recent dynamic contour.",
    ),
    (
        63,
        "63. Moderate attack; use for a restrained melodic statement. Choose for one velocity step more strength than 62, or one less than 64, when shaping the recent dynamic contour.",
    ),
    (
        64,
        "64. Moderate attack; use for a restrained melodic statement. Choose for one velocity step more strength than 63, or one less than 65, when shaping the recent dynamic contour.",
    ),
    (
        65,
        "65. Firm attack; use for a more present phrase or a growing gesture. Choose for one velocity step more strength than 64, or one less than 66, when shaping the recent dynamic contour.",
    ),
    (
        66,
        "66. Firm attack; use for a more present phrase or a growing gesture. Choose for one velocity step more strength than 65, or one less than 67, when shaping the recent dynamic contour.",
    ),
    (
        67,
        "67. Firm attack; use for a more present phrase or a growing gesture. Choose for one velocity step more strength than 66, or one less than 68, when shaping the recent dynamic contour.",
    ),
    (
        68,
        "68. Firm attack; use for a more present phrase or a growing gesture. Choose for one velocity step more strength than 67, or one less than 69, when shaping the recent dynamic contour.",
    ),
    (
        69,
        "69. Firm attack; use for a more present phrase or a growing gesture. Choose for one velocity step more strength than 68, or one less than 70, when shaping the recent dynamic contour.",
    ),
    (
        70,
        "70. Firm attack; use for a more present phrase or a growing gesture. Choose for one velocity step more strength than 69, or one less than 71, when shaping the recent dynamic contour.",
    ),
    (
        71,
        "71. Firm attack; use for a more present phrase or a growing gesture. Choose for one velocity step more strength than 70, or one less than 72, when shaping the recent dynamic contour.",
    ),
    (
        72,
        "72. Firm attack; use for a more present phrase or a growing gesture. Choose for one velocity step more strength than 71, or one less than 73, when shaping the recent dynamic contour.",
    ),
    (
        73,
        "73. Firm attack; use for a more present phrase or a growing gesture. Choose for one velocity step more strength than 72, or one less than 74, when shaping the recent dynamic contour.",
    ),
    (
        74,
        "74. Firm attack; use for a more present phrase or a growing gesture. Choose for one velocity step more strength than 73, or one less than 75, when shaping the recent dynamic contour.",
    ),
    (
        75,
        "75. Firm attack; use for a more present phrase or a growing gesture. Choose for one velocity step more strength than 74, or one less than 76, when shaping the recent dynamic contour.",
    ),
    (
        76,
        "76. Firm attack; use for a more present phrase or a growing gesture. Choose for one velocity step more strength than 75, or one less than 77, when shaping the recent dynamic contour.",
    ),
    (
        77,
        "77. Firm attack; use for a more present phrase or a growing gesture. Choose for one velocity step more strength than 76, or one less than 78, when shaping the recent dynamic contour.",
    ),
    (
        78,
        "78. Firm attack; use for a more present phrase or a growing gesture. Choose for one velocity step more strength than 77, or one less than 79, when shaping the recent dynamic contour.",
    ),
    (
        79,
        "79. Firm attack; use for a more present phrase or a growing gesture. Choose for one velocity step more strength than 78, or one less than 80, when shaping the recent dynamic contour.",
    ),
    (
        80,
        "80. Firm attack; use for a more present phrase or a growing gesture. Choose for one velocity step more strength than 79, or one less than 81, when shaping the recent dynamic contour.",
    ),
    (
        81,
        "81. Strong attack; use for a clear accent or an energized arrival. Choose for one velocity step more strength than 80, or one less than 82, when shaping the recent dynamic contour.",
    ),
    (
        82,
        "82. Strong attack; use for a clear accent or an energized arrival. Choose for one velocity step more strength than 81, or one less than 83, when shaping the recent dynamic contour.",
    ),
    (
        83,
        "83. Strong attack; use for a clear accent or an energized arrival. Choose for one velocity step more strength than 82, or one less than 84, when shaping the recent dynamic contour.",
    ),
    (
        84,
        "84. Strong attack; use for a clear accent or an energized arrival. Choose for one velocity step more strength than 83, or one less than 85, when shaping the recent dynamic contour.",
    ),
    (
        85,
        "85. Strong attack; use for a clear accent or an energized arrival. Choose for one velocity step more strength than 84, or one less than 86, when shaping the recent dynamic contour.",
    ),
    (
        86,
        "86. Strong attack; use for a clear accent or an energized arrival. Choose for one velocity step more strength than 85, or one less than 87, when shaping the recent dynamic contour.",
    ),
    (
        87,
        "87. Strong attack; use for a clear accent or an energized arrival. Choose for one velocity step more strength than 86, or one less than 88, when shaping the recent dynamic contour.",
    ),
    (
        88,
        "88. Strong attack; use for a clear accent or an energized arrival. Choose for one velocity step more strength than 87, or one less than 89, when shaping the recent dynamic contour.",
    ),
    (
        89,
        "89. Strong attack; use for a clear accent or an energized arrival. Choose for one velocity step more strength than 88, or one less than 90, when shaping the recent dynamic contour.",
    ),
    (
        90,
        "90. Strong attack; use for a clear accent or an energized arrival. Choose for one velocity step more strength than 89, or one less than 91, when shaping the recent dynamic contour.",
    ),
    (
        91,
        "91. Strong attack; use for a clear accent or an energized arrival. Choose for one velocity step more strength than 90, or one less than 92, when shaping the recent dynamic contour.",
    ),
    (
        92,
        "92. Strong attack; use for a clear accent or an energized arrival. Choose for one velocity step more strength than 91, or one less than 93, when shaping the recent dynamic contour.",
    ),
    (
        93,
        "93. Strong attack; use for a clear accent or an energized arrival. Choose for one velocity step more strength than 92, or one less than 94, when shaping the recent dynamic contour.",
    ),
    (
        94,
        "94. Strong attack; use for a clear accent or an energized arrival. Choose for one velocity step more strength than 93, or one less than 95, when shaping the recent dynamic contour.",
    ),
    (
        95,
        "95. Strong attack; use for a clear accent or an energized arrival. Choose for one velocity step more strength than 94, or one less than 96, when shaping the recent dynamic contour.",
    ),
    (
        96,
        "96. Strong attack; use for a clear accent or an energized arrival. Choose for one velocity step more strength than 95, or one less than 97, when shaping the recent dynamic contour.",
    ),
    (
        97,
        "97. Very strong attack; use for an emphatic target or an intense passage. Choose for one velocity step more strength than 96, or one less than 98, when shaping the recent dynamic contour.",
    ),
    (
        98,
        "98. Very strong attack; use for an emphatic target or an intense passage. Choose for one velocity step more strength than 97, or one less than 99, when shaping the recent dynamic contour.",
    ),
    (
        99,
        "99. Very strong attack; use for an emphatic target or an intense passage. Choose for one velocity step more strength than 98, or one less than 100, when shaping the recent dynamic contour.",
    ),
    (
        100,
        "100. Very strong attack; use for an emphatic target or an intense passage. Choose for one velocity step more strength than 99, or one less than 101, when shaping the recent dynamic contour.",
    ),
    (
        101,
        "101. Very strong attack; use for an emphatic target or an intense passage. Choose for one velocity step more strength than 100, or one less than 102, when shaping the recent dynamic contour.",
    ),
    (
        102,
        "102. Very strong attack; use for an emphatic target or an intense passage. Choose for one velocity step more strength than 101, or one less than 103, when shaping the recent dynamic contour.",
    ),
    (
        103,
        "103. Very strong attack; use for an emphatic target or an intense passage. Choose for one velocity step more strength than 102, or one less than 104, when shaping the recent dynamic contour.",
    ),
    (
        104,
        "104. Very strong attack; use for an emphatic target or an intense passage. Choose for one velocity step more strength than 103, or one less than 105, when shaping the recent dynamic contour.",
    ),
    (
        105,
        "105. Very strong attack; use for an emphatic target or an intense passage. Choose for one velocity step more strength than 104, or one less than 106, when shaping the recent dynamic contour.",
    ),
    (
        106,
        "106. Very strong attack; use for an emphatic target or an intense passage. Choose for one velocity step more strength than 105, or one less than 107, when shaping the recent dynamic contour.",
    ),
    (
        107,
        "107. Very strong attack; use for an emphatic target or an intense passage. Choose for one velocity step more strength than 106, or one less than 108, when shaping the recent dynamic contour.",
    ),
    (
        108,
        "108. Very strong attack; use for an emphatic target or an intense passage. Choose for one velocity step more strength than 107, or one less than 109, when shaping the recent dynamic contour.",
    ),
    (
        109,
        "109. Very strong attack; use for an emphatic target or an intense passage. Choose for one velocity step more strength than 108, or one less than 110, when shaping the recent dynamic contour.",
    ),
    (
        110,
        "110. Very strong attack; use for an emphatic target or an intense passage. Choose for one velocity step more strength than 109, or one less than 111, when shaping the recent dynamic contour.",
    ),
    (
        111,
        "111. Very strong attack; use for an emphatic target or an intense passage. Choose for one velocity step more strength than 110, or one less than 112, when shaping the recent dynamic contour.",
    ),
    (
        112,
        "112. Very strong attack; use for an emphatic target or an intense passage. Choose for one velocity step more strength than 111, or one less than 113, when shaping the recent dynamic contour.",
    ),
    (
        113,
        "113. Near-maximum attack; use for a forceful climax when the phrase supports it. Choose for one velocity step more strength than 112, or one less than 114, when shaping the recent dynamic contour.",
    ),
    (
        114,
        "114. Near-maximum attack; use for a forceful climax when the phrase supports it. Choose for one velocity step more strength than 113, or one less than 115, when shaping the recent dynamic contour.",
    ),
    (
        115,
        "115. Near-maximum attack; use for a forceful climax when the phrase supports it. Choose for one velocity step more strength than 114, or one less than 116, when shaping the recent dynamic contour.",
    ),
    (
        116,
        "116. Near-maximum attack; use for a forceful climax when the phrase supports it. Choose for one velocity step more strength than 115, or one less than 117, when shaping the recent dynamic contour.",
    ),
    (
        117,
        "117. Near-maximum attack; use for a forceful climax when the phrase supports it. Choose for one velocity step more strength than 116, or one less than 118, when shaping the recent dynamic contour.",
    ),
    (
        118,
        "118. Near-maximum attack; use for a forceful climax when the phrase supports it. Choose for one velocity step more strength than 117, or one less than 119, when shaping the recent dynamic contour.",
    ),
    (
        119,
        "119. Near-maximum attack; use for a forceful climax when the phrase supports it. Choose for one velocity step more strength than 118, or one less than 120, when shaping the recent dynamic contour.",
    ),
    (
        120,
        "120. Near-maximum attack; use for a forceful climax when the phrase supports it. Choose for one velocity step more strength than 119, or one less than 121, when shaping the recent dynamic contour.",
    ),
    (
        121,
        "121. Near-maximum attack; use for a forceful climax when the phrase supports it. Choose for one velocity step more strength than 120, or one less than 122, when shaping the recent dynamic contour.",
    ),
    (
        122,
        "122. Near-maximum attack; use for a forceful climax when the phrase supports it. Choose for one velocity step more strength than 121, or one less than 123, when shaping the recent dynamic contour.",
    ),
    (
        123,
        "123. Near-maximum attack; use for a forceful climax when the phrase supports it. Choose for one velocity step more strength than 122, or one less than 124, when shaping the recent dynamic contour.",
    ),
    (
        124,
        "124. Near-maximum attack; use for a forceful climax when the phrase supports it. Choose for one velocity step more strength than 123, or one less than 125, when shaping the recent dynamic contour.",
    ),
    (
        125,
        "125. Near-maximum attack; use for a forceful climax when the phrase supports it. Choose for one velocity step more strength than 124, or one less than 126, when shaping the recent dynamic contour.",
    ),
    (
        126,
        "126. Near-maximum attack; use for a forceful climax when the phrase supports it. Choose for one velocity step more strength than 125, or one less than 127, when shaping the recent dynamic contour.",
    ),
    (
        127,
        "127. Near-maximum attack; use for a forceful climax when the phrase supports it. Maximum attack; choose only when the strongest available emphasis fits.",
    ),
];

pub fn get_velocity_options() -> BTreeMap<String, String> {
    VELOCITY_OPTIONS
        .iter()
        .map(|(velocity, description)| (velocity.to_string(), (*description).to_string()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn velocity_choices_cover_every_sounding_attack() {
        let options = get_velocity_options();
        assert_eq!(options.len(), 127);
        assert_eq!(VELOCITY_OPTIONS.len(), 127);
        assert!(!options.contains_key("0"));
        assert!(!options.contains_key("128"));
        for velocity in 1..=127 {
            assert!(options[&velocity.to_string()].starts_with(&format!("{velocity}. ")));
        }
    }
}
