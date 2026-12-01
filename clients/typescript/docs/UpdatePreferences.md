
# UpdatePreferences


## Properties

Name | Type
------------ | -------------
`density` | string
`font_family` | string
`font_size` | number
`notify_email` | boolean
`notify_in_app` | boolean
`notify_run_updates` | boolean
`reduced_motion` | boolean
`theme` | string

## Example

```typescript
import type { UpdatePreferences } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "density": null,
  "font_family": null,
  "font_size": null,
  "notify_email": null,
  "notify_in_app": null,
  "notify_run_updates": null,
  "reduced_motion": null,
  "theme": null,
} satisfies UpdatePreferences

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as UpdatePreferences
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


