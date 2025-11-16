INSERT INTO users (email, password_hash, full_name, first_name, last_name, middle_name)
VALUES
('test_user_1@gmail.com', crypt('password1', gen_salt('bf', 11)), 'Tester A Mctestface', 'Tester', 'Mctestface', 'A'),
('test_user_2@gmail.com', crypt('password2', gen_salt('bf', 11)), 'Chester Waddington', 'Chester', 'Waddington', null),
('test_user_3@gmail.com', crypt('password3', gen_salt('bf', 11)), 'Barbara L Pensworth', 'Barbara', 'Pensworth', 'L');
