from django import forms


class SurveyForm(forms.Form):
    answered = forms.NullBooleanField()
